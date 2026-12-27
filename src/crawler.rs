//! The crawl itself: a breadth-first walk of the site with a fixed number
//! of requests in flight.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use reqwest::header::{
    ACCEPT, ACCEPT_ENCODING, CACHE_CONTROL, CONTENT_ENCODING, CONTENT_TYPE, DATE, EXPIRES,
    HeaderMap, HeaderValue, LINK, LOCATION, STRICT_TRANSPORT_SECURITY,
};
use reqwest::{Client, ClientBuilder, Response, redirect};
use tokio::task::JoinSet;
use tokio::time::Instant;
use url::Url;

use crate::config::{Config, Mode, Settings};
use crate::loads::{Loads, Parent};
use crate::model::{
    CrawlResult, Edge, Hreflang, LinkKind, Load, LoadKind, Page, RobotsInfo, SitemapFile,
};
use crate::robots::Robots;
use crate::urls::{self, Scope};
use crate::{
    css, headers, link_graph, parse,
    sitemap::{self, Sitemaps},
};

/// robots.txt is cut at this size, like Google does.
const MAX_ROBOTS_BYTES: usize = 500 * 1024;
/// Redirects followed to get to robots.txt or to a sitemap.
const MAX_AUX_REDIRECTS: usize = 5;

/// An address that no site has, to see what it answers then. It is always the
/// same, so that whoever looks at the logs of the server knows what it is.
const MISSING_PAGE: &str = "crawlroad-asks-for-a-page-that-does-not-exist";

/// A URL waiting to be requested.
#[derive(Debug, Clone)]
struct Task {
    url: Url,
    /// Clicks from the seed; `None` for external URLs and for the ones that
    /// no page links to.
    depth: Option<u32>,
    internal: bool,
    /// Whether links found on this page are added to the queue.
    follow: bool,
    /// What it is, when it is asked for because a page loads it.
    load: Option<LoadKind>,
    /// The page where it was found, if a link or a redirect led to it.
    found_on: Option<Arc<str>>,
}

/// What came back from a request.
struct Fetched {
    page: Page,
    /// What a style sheet loads.
    loads: Vec<Load>,
    /// `Strict-Transport-Security`.
    hsts: Option<String>,
}

impl Fetched {
    fn new(task: &Task) -> Self {
        Self {
            page: Page {
                url: task.url.to_string(),
                internal: task.internal,
                depth: task.depth,
                ..Page::default()
            },
            loads: Vec::new(),
            hsts: None,
        }
    }

    /// Nothing: robots.txt does not let us ask.
    fn blocked(task: &Task) -> Self {
        let mut fetched = Self::new(task);
        fetched.page.blocked_by_robots = true;
        fetched
    }
}

/// What a crawl is asking for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The start URL and what its links lead to, or the ones of a list or of a
    /// sitemap.
    Pages,
    /// The ones that no page links to.
    Unlinked,
    /// The style sheets, the scripts and the fonts.
    Resources,
}

/// Reported as every answer arrives.
pub struct Progress<'a> {
    pub done: usize,
    pub queued: usize,
    pub page: &'a Page,
    pub phase: Phase,
    /// The page where it was found, if a link or a redirect led to it.
    pub found_on: Option<&'a str>,
}

#[derive(Default)]
struct Frontier {
    seen: HashSet<String>,
    queue: VecDeque<Task>,
}

impl Frontier {
    fn push(&mut self, task: Task) {
        if self.seen.insert(task.url.to_string()) {
            self.queue.push_back(task);
        }
    }

    /// Queue a URL of the site that is not there because of a link.
    fn push_unlinked(&mut self, url: &str, cfg: &Config) {
        if let Ok(url) = Url::parse(url)
            && cfg.passes_filters(url.as_str())
        {
            self.push(Task {
                url,
                depth: None,
                internal: true,
                follow: false,
                load: None,
                found_on: None,
            });
        }
    }

    /// Queue a file that a page or a style sheet loads, under the same rules as
    /// an image. `depth` is the one it would have.
    fn push_load(
        &mut self,
        url: &str,
        kind: LoadKind,
        depth: Option<u32>,
        cfg: &Config,
        scope: &Scope,
    ) {
        let (Ok(url), Some(depth)) = (Url::parse(url), depth) else {
            return;
        };
        let internal = scope.contains(&url);
        let wanted = if internal {
            cfg.max_depth.is_none_or(|max| depth <= max) && cfg.passes_filters(url.as_str())
        } else {
            cfg.check_external
        };
        if wanted {
            self.push(Task {
                url,
                depth: internal.then_some(depth),
                internal,
                follow: false,
                load: Some(kind),
                found_on: None,
            });
        }
    }

    /// Decide what to do with a URL found on `parent`.
    fn discover(
        &mut self,
        url: Url,
        parent: &Task,
        via_redirect: bool,
        cfg: &Config,
        scope: &Scope,
    ) {
        if self.seen.contains(url.as_str()) {
            return;
        }
        if !scope.contains(&url) {
            if cfg.check_external {
                self.push(Task {
                    url,
                    depth: None,
                    internal: false,
                    follow: false,
                    load: parent.load.filter(|_| via_redirect),
                    found_on: Some(parent.url.as_str().into()),
                });
            }
            return;
        }
        if via_redirect {
            // Always resolve redirects, so chains are complete.
            self.push(Task {
                url,
                depth: parent.depth,
                internal: true,
                follow: parent.follow,
                load: parent.load,
                found_on: Some(parent.url.as_str().into()),
            });
            return;
        }
        if !parent.follow {
            return;
        }
        let depth = parent.depth.map(|d| d + 1);
        if let (Some(max), Some(depth)) = (cfg.max_depth, depth)
            && depth > max
        {
            return;
        }
        if !cfg.passes_filters(url.as_str()) {
            return;
        }
        self.push(Task {
            url,
            depth,
            internal: true,
            follow: true,
            load: None,
            found_on: Some(parent.url.as_str().into()),
        });
    }
}

/// Spaces out requests to the same host.
#[derive(Default)]
struct Throttle {
    next_slot: Mutex<HashMap<String, Instant>>,
}

impl Throttle {
    async fn wait(&self, host: &str, delay: Duration) {
        if delay.is_zero() {
            return;
        }
        let slot = {
            let mut next_slot = self.next_slot.lock().expect("throttle lock");
            let now = Instant::now();
            let slot = next_slot
                .get(host)
                .copied()
                .filter(|t| *t > now)
                .unwrap_or(now);
            next_slot.insert(host.to_string(), slot + delay);
            slot
        };
        tokio::time::sleep_until(slot).await;
    }
}

/// A short, readable reason for a failed request.
pub fn describe_error(error: &reqwest::Error) -> String {
    if error.is_timeout() {
        return "timed out".into();
    }
    // The innermost cause is the informative one (DNS, TLS, refused...).
    let mut cause: &dyn std::error::Error = error;
    while let Some(next) = cause.source() {
        cause = next;
    }
    let kind = if error.is_connect() {
        "connection failed"
    } else if error.is_redirect() {
        "redirect failed"
    } else if error.is_body() || error.is_decode() {
        "bad response body"
    } else {
        "request failed"
    };
    let text = format!("{kind}: {cause}");
    match text.char_indices().nth(200) {
        Some((cut, _)) => format!("{}…", &text[..cut]),
        None => text,
    }
}

/// `Accept` for a page.
const PAGE: &str = "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8";
/// And for what a page loads. Some servers answer with a page to anyone who
/// accepts one, whatever they ask for.
const ANYTHING: &str = "*/*";

/// The client of the crawl, which leaves the compressed answers as they come:
/// [`headers::decompress`] undoes them.
fn build_client(cfg: &Config) -> Result<Client> {
    let mut headers = HeaderMap::new();
    let encodings = HeaderValue::from_static(headers::ACCEPT_ENCODING);
    headers.insert(ACCEPT_ENCODING, encodings);
    client_builder(cfg)
        .redirect(redirect::Policy::none())
        .default_headers(headers)
        .no_gzip()
        .no_brotli()
        .no_deflate()
        .build()
        .context("could not set up the HTTP client")
}

/// The one for robots.txt and the sitemaps. See [`get_following`].
fn build_aux_client(cfg: &Config) -> Result<Client> {
    let headers = HeaderMap::from_iter([(ACCEPT, HeaderValue::from_static(PAGE))]);
    client_builder(cfg)
        .redirect(redirect::Policy::none())
        .default_headers(headers)
        .build()
        .context("could not set up the HTTP client")
}

fn client_builder(cfg: &Config) -> ClientBuilder {
    Client::builder()
        .user_agent(&cfg.user_agent)
        .timeout(cfg.timeout)
        .connect_timeout(cfg.timeout.min(Duration::from_secs(10)))
}

fn robots_url(url: &Url) -> Url {
    let mut robots = url.clone();
    robots.set_path("/robots.txt");
    robots.set_query(None);
    robots.set_fragment(None);
    robots
}

/// Ask for `url` and go where it redirects. Hop by hop, and not left to the HTTP
/// library, because it would take the headers of [`Config::headers`] to other
/// sites. If it fails, the reason.
pub(crate) async fn get_following(
    client: &Client,
    mut url: Url,
    cfg: &Config,
) -> Result<Response, String> {
    for _ in 0..=MAX_AUX_REDIRECTS {
        let response = cfg.request(client, url.clone()).send().await;
        let response = response.map_err(|error| describe_error(&error))?;
        let next = match response.status().as_u16() {
            301 | 302 | 303 | 307 | 308 => response.headers().get(LOCATION),
            _ => None,
        };
        let next = next
            .and_then(|location| url.join(&String::from_utf8_lossy(location.as_bytes())).ok())
            .filter(|next| matches!(next.scheme(), "http" | "https"));
        match next {
            Some(next) => url = next,
            None => return Ok(response),
        }
    }
    Err("redirect failed: too many redirects".into())
}

async fn fetch_robots(client: &Client, url: &Url, cfg: &Config) -> Robots {
    let Ok(response) = get_following(client, robots_url(url), cfg).await else {
        return Robots::allow_all(None);
    };
    let status = response.status().as_u16();
    let body = response.bytes().await.unwrap_or_default();
    Robots::from_response(status, &body[..body.len().min(MAX_ROBOTS_BYTES)])
}

fn is_html(content_type: &str) -> bool {
    let mime = content_type.split(';').next().unwrap_or_default().trim();
    mime.eq_ignore_ascii_case("text/html") || mime.eq_ignore_ascii_case("application/xhtml+xml")
}

async fn fetch(client: &Client, task: &Task, cfg: &Config) -> Fetched {
    let mut fetched = Fetched::new(task);
    let page = &mut fetched.page;

    let started = Instant::now();
    let accept = if task.load.is_some() { ANYTHING } else { PAGE };
    let request = cfg.request(client, task.url.clone());
    let mut response = match request.header(ACCEPT, accept).send().await {
        Ok(response) => response,
        Err(error) => {
            page.error = Some(describe_error(&error));
            return fetched;
        }
    };
    page.response_ms = Some(started.elapsed().as_millis() as u64);

    let status = response.status();
    page.status = Some(status.as_u16());
    let length = response.content_length();
    {
        let headers = response.headers();
        // A header can come several times: it is the same as once with commas.
        let all = |name: &str| -> Option<String> {
            let values = headers.get_all(name).iter();
            let values: Vec<_> = values
                .map(|v| String::from_utf8_lossy(v.as_bytes()))
                .collect();
            (!values.is_empty()).then(|| values.join(", "))
        };
        page.content_type = headers
            .get(CONTENT_TYPE)
            .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned());
        page.x_robots_tag = all("x-robots-tag");
        page.content_encoding = all(CONTENT_ENCODING.as_str())
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| !matches!(value.as_str(), "" | "identity"));
        page.cache_control = all(CACHE_CONTROL.as_str());
        page.cached_for_secs = headers::cached_for(
            page.cache_control.as_deref(),
            all(EXPIRES.as_str()).as_deref(),
            all(DATE.as_str()).as_deref(),
        );
        if task.url.scheme() == "https" {
            fetched.hsts = headers
                .get(STRICT_TRANSPORT_SECURITY)
                .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned());
        }
        for value in headers.get_all(LINK) {
            let said = parse::link_header(&String::from_utf8_lossy(value.as_bytes()), &task.url);
            page.hreflang_header.extend(said.hreflang);
            page.canonical_header.extend(said.canonical);
        }
        if status.is_redirection() {
            page.redirect_to = headers
                .get(LOCATION)
                .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
                .and_then(|location| task.url.join(location.trim()).ok())
                .filter(|target| matches!(target.scheme(), "http" | "https"))
                .map(|target| urls::normalize(target).into());
        }
    }
    let compressed = page.content_encoding.is_some();
    if compressed {
        page.transferred_bytes = length;
    } else {
        page.size_bytes = length;
    }

    // Only the HTML and the style sheets of the site itself are read; for
    // everything else the headers are all we need. Except the size of what a
    // page loads, when they do not say it.
    let html = page.content_type.as_deref().is_some_and(is_html);
    let is_page = html && task.load.is_none();
    let is_sheet = !html && task.load == Some(LoadKind::Stylesheet);
    let to_weigh = length.is_none() && (task.load.is_some() || page.is_type("image/"));
    let read = is_page || is_sheet;
    if !(task.internal && status.as_u16() == 200 && (read || to_weigh)) {
        return fetched;
    }

    let mut body = Vec::new();
    let mut weight = 0;
    let mut cut = false;
    loop {
        match response.chunk().await {
            Ok(Some(chunk)) => {
                let room = cfg.max_body_bytes - weight;
                let chunk = &chunk[..chunk.len().min(room)];
                weight += chunk.len();
                if read {
                    body.extend_from_slice(chunk);
                }
                if chunk.len() == room {
                    cut = true;
                    break;
                }
            }
            Ok(None) => break,
            Err(error) => {
                page.error = Some(describe_error(&error));
                cut = true;
                break;
            }
        }
    }
    if compressed {
        page.transferred_bytes = Some(weight as u64);
    } else {
        page.size_bytes = Some(weight as u64);
    }
    if !read {
        return fetched;
    }

    let content_type = page.content_type.clone();
    let encoding = page.content_encoding.clone().unwrap_or_default();
    let max = cfg.max_body_bytes;
    let url = task.url.clone();
    let extract = cfg.extract.clone();
    let failed = page.error.is_some();
    let done = tokio::task::spawn_blocking(move || {
        let (body, error) = headers::decompress(body, &encoding, max);
        let text = parse::decode(&body, content_type.as_deref());
        let (html, loads) = if is_page {
            (Some(parse::parse(&text, &url)), Vec::new())
        } else {
            (None, css::loads(&text, &url))
        };
        // If nothing can be read, nothing is known of what the page says.
        let html = html.filter(|_| !(failed || error.is_some()) || !body.is_empty());
        let extracted = html.as_ref().filter(|_| !extract.is_empty());
        let extracted = extracted.map(|_| extract.run(&text)).unwrap_or_default();
        (body.len() as u64, error, html, loads, extracted)
    });
    if let Ok((size, error, html, loads, extracted)) = done.await {
        page.size_bytes = Some(size);
        // What is cut cannot be undone to the end, and that is not an error.
        if let Some(error) = error.filter(|_| !cut) {
            page.error = Some(format!("bad response body: {error}"));
        }
        page.html = html;
        page.extracted = extracted;
        fetched.loads = loads;
    }
    fetched
}

/// Ask for a page that does not exist, next to the start page, and return what
/// the site answers. It is one request, and only if robots.txt, the filters and
/// the rules in use let it.
async fn fetch_missing_page(
    client: &Client,
    pages: &[Page],
    robots: &HashMap<String, Arc<Robots>>,
    cfg: &Config,
) -> Option<Page> {
    let off = |code: &&str| cfg.disabled_rules.contains(code);
    if ["soft-404", "no-404-status"].iter().all(off) {
        return None;
    }
    // Where the redirects of the start URL end.
    let mut read = pages.iter().filter(|page| page.html.is_some());
    let start = read.find(|page| page.internal && page.depth == Some(0))?;
    let url = Url::parse(&start.url).ok()?.join(MISSING_PAGE).ok()?;
    // The start page was read, so its robots.txt is known.
    let robots = robots.get(&url.origin().ascii_serialization());
    let robots = robots.filter(|_| cfg.respect_robots);
    if !cfg.passes_filters(url.as_str()) || robots.is_some_and(|r| !r.allowed(url.as_str())) {
        return None;
    }
    let crawl_delay = robots.and_then(|robots| robots.crawl_delay);
    tokio::time::sleep(cfg.delay.max(crawl_delay.unwrap_or_default())).await;
    let task = Task {
        url,
        depth: None,
        internal: true,
        follow: false,
        load: None,
        found_on: None,
    };
    let mut page = fetch(client, &task, cfg).await.page;
    if let Some(html) = &mut page.html {
        html.links.clear();
        html.loads.clear();
    }
    Some(page)
}

/// What the crawl has gathered.
struct Record<'a> {
    cfg: &'a Config,
    scope: &'a Scope,
    in_sitemap: HashSet<&'a str>,
    /// The hreflang annotations of the sitemaps that no page has taken yet.
    sitemap_hreflang: HashMap<String, Vec<Hreflang>>,
    frontier: Frontier,
    pages: Vec<Page>,
    edges: Vec<Edge>,
    /// The other language versions that the pages name.
    alternates: Vec<String>,
    /// The style sheets, scripts and fonts.
    loads: Loads,
    hsts: BTreeMap<String, String>,
}

impl Record<'_> {
    /// Write down what came back for `task`, and queue what it leads to.
    fn add(&mut self, task: &Task, fetched: Fetched) {
        let (cfg, scope) = (self.cfg, self.scope);
        let mut page = fetched.page;
        if let (true, Some(value), Some(host)) = (page.internal, fetched.hsts, task.url.host_str())
        {
            self.hsts.entry(host.into()).or_insert(value);
        }
        page.in_sitemap = self.in_sitemap.contains(page.url.as_str());
        page.hreflang_sitemap = self.sitemap_hreflang.remove(&page.url).unwrap_or_default();
        if page.internal && !page.blocked_by_robots {
            let named = page.hreflang().map(|(_, found)| &found.href);
            self.alternates.extend(
                named
                    .filter(|url| !self.frontier.seen.contains(*url))
                    .filter(|url| Url::parse(url).is_ok_and(|url| scope.contains(&url)))
                    .cloned(),
            );
        }

        if let Some(target) = page.redirect_to.as_deref().and_then(|t| Url::parse(t).ok()) {
            if let Some(kind) = task.load {
                let url = target.to_string();
                let redirect = Parent::Redirect(&page.url);
                self.loads.add(Load { url, kind }, redirect, task.depth);
            }
            self.frontier.discover(target, task, true, cfg, scope);
        }
        for load in fetched.loads {
            self.loads
                .add(load, Parent::Stylesheet(&page.url), task.depth);
        }

        if let Some(html) = page.html.as_mut() {
            let depth = task.depth.filter(|_| task.follow).map(|d| d + 1);
            for load in std::mem::take(&mut html.loads) {
                if cfg.mode.follows_links() {
                    self.loads.add(load, Parent::Page(self.pages.len()), depth);
                }
            }
            // One that does not wait is a redirect. One that waits is like a
            // link: people can read the page, and go or not.
            if let Some(refresh) = &html.meta_refresh
                && let Ok(target) = Url::parse(&refresh.url)
            {
                let at_once = refresh.seconds == 0;
                self.frontier.discover(target, task, at_once, cfg, scope);
            }
            // Where the first link to each URL is, in `edges`.
            let mut on_page: HashMap<(String, LinkKind), usize> = HashMap::new();
            for link in std::mem::take(&mut html.links) {
                let Ok(target) = Url::parse(&link.url) else {
                    continue;
                };
                match on_page.entry((link.url.clone(), link.kind)) {
                    Entry::Occupied(first) => {
                        if link.kind == LinkKind::Anchor {
                            self.edges[*first.get()].merge(link);
                        }
                        continue;
                    }
                    Entry::Vacant(first) => first.insert(self.edges.len()),
                };
                let internal = scope.contains(&target);
                if link.kind == LinkKind::Anchor {
                    if internal {
                        html.internal_links += 1;
                    } else {
                        html.external_links += 1;
                    }
                }
                self.edges.push(Edge {
                    from: page.url.clone(),
                    to: link.url,
                    kind: link.kind,
                    text: link.text,
                    nofollow: link.nofollow,
                    internal,
                    other_texts: link.other_texts,
                    also_followed: false,
                });
                self.frontier.discover(target, task, false, cfg, scope);
            }
        }
        self.pages.push(page);
    }
}

/// Click depth is only exact once the whole link graph is known: a redirect costs
/// no click, so a page can be reached through a long path before the short one has
/// been seen.
fn recompute_depths(seed: &str, pages: &mut [Page], edges: &[Edge]) {
    let mut out: HashMap<&str, Vec<(&str, u32)>> = HashMap::new();
    for edge in edges.iter().filter(|e| e.internal) {
        out.entry(&edge.from).or_default().push((&edge.to, 1));
    }
    let redirects: Vec<(String, String)> = pages
        .iter()
        .filter_map(|p| Some((p.url.clone(), p.redirect_to.clone()?)))
        .collect();
    for (from, to) in &redirects {
        out.entry(from).or_default().push((to, 0));
    }
    let refreshes: Vec<(String, String, u32)> = pages
        .iter()
        .filter_map(|p| {
            let refresh = p.html.as_ref()?.meta_refresh.as_ref()?;
            let clicks = u32::from(refresh.seconds > 0);
            Some((p.url.clone(), refresh.url.clone(), clicks))
        })
        .collect();
    for (from, to, clicks) in &refreshes {
        out.entry(from).or_default().push((to, *clicks));
    }

    // 0-1 breadth-first search: following a redirect costs no click, and
    // neither does a meta refresh that does not wait.
    let mut depth: HashMap<&str, u32> = HashMap::from([(seed, 0)]);
    let mut queue = VecDeque::from([(seed, 0u32)]);
    while let Some((url, d)) = queue.pop_front() {
        if depth.get(url).is_some_and(|best| *best < d) {
            continue;
        }
        for &(next, cost) in out.get(url).map(Vec::as_slice).unwrap_or_default() {
            let candidate = d + cost;
            if depth.get(next).is_none_or(|best| candidate < *best) {
                depth.insert(next, candidate);
                if cost == 0 {
                    queue.push_front((next, candidate));
                } else {
                    queue.push_back((next, candidate));
                }
            }
        }
    }

    let depth: HashMap<String, u32> = depth.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    for page in pages.iter_mut().filter(|p| p.depth.is_some()) {
        if let Some(d) = depth.get(&page.url) {
            page.depth = Some(*d);
        }
    }
}

/// The URLs that a crawl of only the sitemaps asks for. That there are none is an
/// error: a report about nothing would say that nothing is wrong.
fn only_in_sitemaps(sitemaps: &Sitemaps, cfg: &Config) -> Result<Vec<String>> {
    let read = |file: &&SitemapFile| file.status == Some(200);
    if !sitemaps.files.iter().any(|file| read(&file)) {
        let tried = sitemaps.files.iter().map(|file| {
            let why = file.error.clone();
            let why = why.or(file.status.map(|status| status.to_string()));
            format!("{} ({})", file.url, why.unwrap_or_default())
        });
        bail!(
            "there is no sitemap to read. Tried {}",
            tried.collect::<Vec<_>>().join(", ")
        );
    }
    let host = cfg.seed.host_str().unwrap_or_default();
    if sitemaps.pages.is_empty() {
        let pages = sitemaps.files.iter().filter(|file| !file.is_index);
        match pages.map(|file| file.entries).sum::<usize>() {
            0 => bail!("the sitemaps of {host} are empty"),
            1 => bail!("the sitemaps of {host} have 1 URL, and it is not on {host}"),
            n => bail!("the sitemaps of {host} have {n} URLs, and none is on {host}"),
        }
    }
    let wanted = sitemaps.pages.iter().filter(|url| cfg.passes_filters(url));
    let wanted: Vec<String> = wanted.cloned().collect();
    if wanted.is_empty() {
        bail!(
            "the filters (--include, --exclude and the ones of the settings file) leave out \
             every URL of the sitemaps"
        );
    }
    Ok(wanted)
}

/// Crawl the site described by `cfg`.
///
/// `stop` ends the crawl early when it completes (the CLI passes Ctrl-C);
/// what was gathered until then is returned. `on_progress` is called after
/// each URL.
pub async fn crawl<S, P>(cfg: Config, stop: S, mut on_progress: P) -> Result<CrawlResult>
where
    S: Future<Output = ()>,
    P: FnMut(Progress<'_>),
{
    let started = Instant::now();
    let started_at = chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false);
    let cfg = Arc::new(cfg);
    let client = build_client(&cfg)?;
    let aux_client = build_aux_client(&cfg)?;
    let scope = Scope::new(&cfg.seed, cfg.include_subdomains);
    let seed = urls::normalize(cfg.seed.clone());
    let throttle = Arc::new(Throttle::default());

    // robots.txt, one per origin, fetched the first time the origin is seen.
    let mut robots_cache: HashMap<String, Arc<Robots>> = HashMap::new();
    let mut robots_info = None;
    let mut sitemaps = Sitemaps::default();

    if cfg.respect_robots || cfg.use_sitemaps {
        let robots = Arc::new(fetch_robots(&aux_client, &seed, &cfg).await);
        robots_info = Some(RobotsInfo {
            url: robots_url(&seed).into(),
            status: robots.status,
            crawl_delay_secs: robots.crawl_delay.map(|d| d.as_secs_f32()),
        });
        if cfg.use_sitemaps {
            let mut start: Vec<Url> = robots
                .sitemaps
                .iter()
                .filter_map(|s| Url::parse(s.trim()).ok().map(urls::normalize))
                .collect();
            if start.is_empty()
                && let Ok(default) = seed.join("/sitemap.xml")
            {
                start.push(default);
            }
            sitemaps = sitemap::collect(&aux_client, start, &scope, &cfg).await;
        }
        robots_cache.insert(seed.origin().ascii_serialization(), robots);
    }
    let mut frontier = Frontier::default();
    match cfg.mode {
        Mode::Site => frontier.push(Task {
            url: seed.clone(),
            depth: Some(0),
            internal: true,
            follow: true,
            load: None,
            found_on: None,
        }),
        // What the list says goes before what the filters do.
        Mode::List => cfg.list.iter().for_each(|url| {
            frontier.push(Task {
                url: url.clone(),
                depth: None,
                internal: true,
                follow: false,
                load: None,
                found_on: None,
            });
        }),
        Mode::Sitemap => only_in_sitemaps(&sitemaps, &cfg)?
            .iter()
            .for_each(|url| frontier.push_unlinked(url, &cfg)),
    }
    let follows_links = cfg.mode.follows_links();
    let Sitemaps {
        files: sitemap_files,
        pages: sitemap_pages,
        hreflang: sitemap_hreflang,
    } = sitemaps;
    let mut record = Record {
        cfg: &cfg,
        scope: &scope,
        in_sitemap: sitemap_pages.iter().map(String::as_str).collect(),
        sitemap_hreflang,
        frontier,
        pages: Vec::new(),
        edges: Vec::new(),
        alternates: Vec::new(),
        loads: Loads::default(),
        hsts: BTreeMap::new(),
    };

    let mut running: JoinSet<(Task, Fetched)> = JoinSet::new();
    // The answers arrive in any order, and what is found in each one decides
    // what is asked for next. So that the same site always gives the same
    // crawl, they are written down in the order they were asked for: `waiting`
    // has the ones that came before their turn. `None` is one that was lost.
    let mut turns: HashMap<tokio::task::Id, usize> = HashMap::new();
    let mut waiting: BTreeMap<usize, Option<(Task, Fetched)>> = BTreeMap::new();
    let (mut asked, mut written) = (0usize, 0usize);
    let mut internal_requested = 0usize;
    let mut truncated = false;
    let mut interrupted = false;
    let mut sitemap_pass_done = false;
    // The first URL in `pages` that is there only because a page loads it.
    let mut first_load = None;
    let mut phase = Phase::Pages;
    tokio::pin!(stop);

    loop {
        // Fill the free slots.
        while running.len() < cfg.concurrency.max(1) {
            let Some(task) = record.frontier.queue.pop_front() else {
                break;
            };
            let mut delay = cfg.delay;
            if task.internal {
                if internal_requested >= cfg.max_pages {
                    truncated = true;
                    continue;
                }
                if cfg.respect_robots {
                    let origin = task.url.origin().ascii_serialization();
                    let robots = match robots_cache.get(&origin) {
                        Some(robots) => robots.clone(),
                        None => {
                            let robots = Arc::new(fetch_robots(&aux_client, &task.url, &cfg).await);
                            robots_cache.insert(origin, robots.clone());
                            robots
                        }
                    };
                    if !robots.allowed(task.url.as_str()) {
                        let fetched = Fetched::blocked(&task);
                        on_progress(Progress {
                            done: record.pages.len() + waiting.len() + 1,
                            queued: record.frontier.queue.len() + running.len(),
                            page: &fetched.page,
                            phase,
                            found_on: task.found_on.as_deref(),
                        });
                        waiting.insert(asked, Some((task, fetched)));
                        asked += 1;
                        continue;
                    }
                    if let Some(crawl_delay) = robots.crawl_delay {
                        delay = delay.max(crawl_delay);
                    }
                }
                internal_requested += 1;
            }
            let client = client.clone();
            let cfg = cfg.clone();
            let throttle = throttle.clone();
            let request = running.spawn(async move {
                throttle
                    .wait(task.url.host_str().unwrap_or_default(), delay)
                    .await;
                let fetched = fetch(&client, &task, &cfg).await;
                (task, fetched)
            });
            turns.insert(request.id(), asked);
            asked += 1;
        }

        if let Some(done) = waiting.remove(&written) {
            written += 1;
            if let Some((task, fetched)) = done {
                record.add(&task, fetched);
            }
            continue;
        }

        if running.is_empty() {
            // Nothing left to follow. Last passes: URLs that no page links to,
            // but that are listed in the sitemap and then, as long as there are
            // new ones, that a page names as its version in another language.
            let frontier = &mut record.frontier;
            if !truncated && cfg.looks_for_unlinked() {
                if !sitemap_pass_done {
                    sitemap_pass_done = true;
                    sitemap_pages
                        .iter()
                        .for_each(|url| frontier.push_unlinked(url, &cfg));
                }
                if frontier.queue.is_empty() {
                    std::mem::take(&mut record.alternates)
                        .iter()
                        .for_each(|url| frontier.push_unlinked(url, &cfg));
                }
                if !frontier.queue.is_empty() {
                    phase = Phase::Unlinked;
                    continue;
                }
            }
            // And when there are no pages left, what they load: first what they
            // name, and then what the style sheets do. They go last so that they
            // never take the place of a page when there is a limit.
            if !truncated && cfg.check_resources && follows_links {
                first_load.get_or_insert(record.pages.len());
                for (url, kind, depth) in record.loads.take_new() {
                    frontier.push_load(&url, kind, depth, &cfg, &scope);
                }
                if !frontier.queue.is_empty() {
                    phase = Phase::Resources;
                    continue;
                }
            }
            break;
        }

        let joined = tokio::select! {
            _ = &mut stop => {
                interrupted = true;
                running.abort_all();
                break;
            }
            joined = running.join_next_with_id() => joined,
        };
        let (id, done) = match joined {
            Some(Ok((id, done))) => (id, Some(done)),
            Some(Err(error)) => (error.id(), None),
            None => continue,
        };
        let turn = turns.remove(&id).expect("every request has its turn");
        if let Some((task, fetched)) = &done {
            on_progress(Progress {
                done: record.pages.len() + waiting.len() + 1,
                queued: record.frontier.queue.len() + running.len(),
                page: &fetched.page,
                phase,
                found_on: task.found_on.as_deref(),
            });
        }
        waiting.insert(turn, done);
    }
    // What came before the crawl was stopped, although something is missing in
    // between.
    for (task, fetched) in waiting.into_values().flatten() {
        record.add(&task, fetched);
    }
    let Record {
        mut pages,
        edges,
        loads,
        hsts,
        ..
    } = record;

    let mut missing_page = None;
    if !interrupted {
        missing_page = tokio::select! {
            _ = &mut stop => None,
            page = fetch_missing_page(&client, &pages, &robots_cache, &cfg) => page,
        };
    }

    recompute_depths(seed.as_str(), &mut pages, &edges);
    let first_load = first_load.unwrap_or(pages.len());
    loads.settle(&mut pages, first_load);
    // Without following links, most of the ones a page has are not known.
    if follows_links {
        link_graph::set_scores(&mut pages, &edges);
    }

    let settings = Settings::new(&cfg);
    Ok(CrawlResult {
        command: settings.command(&seed),
        config: settings.config_file_text(),
        seed: seed.into(),
        started: started_at,
        settings,
        pages,
        edges,
        robots: robots_info,
        sitemaps: sitemap_files,
        sitemap_urls: sitemap_pages.len(),
        missing_page,
        hsts,
        duration: started.elapsed(),
        truncated,
        interrupted,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(url: &str, depth: u32, redirect_to: Option<&str>) -> Page {
        Page {
            url: url.into(),
            internal: true,
            depth: Some(depth),
            redirect_to: redirect_to.map(String::from),
            ..Page::default()
        }
    }

    fn edge(from: &str, to: &str) -> Edge {
        Edge {
            from: from.into(),
            to: to.into(),
            kind: LinkKind::Anchor,
            text: String::new(),
            nofollow: false,
            internal: true,
            other_texts: Vec::new(),
            also_followed: false,
        }
    }

    #[test]
    fn depth_takes_the_shortest_path_and_redirects_are_free() {
        // seed -> a -> b -> c, but also seed -> old =301=> c
        let mut pages = vec![
            page("s", 0, None),
            page("a", 1, None),
            page("b", 2, None),
            page("c", 3, None),
            page("old", 1, Some("c")),
        ];
        let edges = vec![
            edge("s", "a"),
            edge("a", "b"),
            edge("b", "c"),
            edge("s", "old"),
        ];
        recompute_depths("s", &mut pages, &edges);
        let depth = |url: &str| pages.iter().find(|p| p.url == url).unwrap().depth;
        assert_eq!(depth("b"), Some(2));
        assert_eq!(depth("old"), Some(1));
        assert_eq!(depth("c"), Some(1));
    }

    #[test]
    fn html_content_types() {
        assert!(is_html("text/html"));
        assert!(is_html("Text/HTML; charset=utf-8"));
        assert!(is_html("application/xhtml+xml"));
        assert!(!is_html("application/pdf"));
        assert!(!is_html("image/png"));
    }
}
