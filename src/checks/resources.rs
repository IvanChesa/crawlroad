//! The files a page loads, how they travel and how long they are kept.
//!
//! These rules look at the file, or at the server that sends all of them: a
//! style sheet that every page loads is one finding, and so is a server that
//! compresses nothing.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use url::Url;

use super::{Family, Issues, Need, ONLY_THE_PAGE, Severity, Site, rule};
use crate::detail::{Answer, Detail, Part, also, cantidad, plural};
use crate::explanations::{Lang, resources as texts};
use crate::headers;
use crate::limits::{Limit, Unit};
use crate::model::{LinkKind, LoadKind, Loaded, Page};
use crate::saved::present;
use crate::urls;

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule(
            "mixed-content",
            Severity::Error,
            &texts::MIXED_CONTENT,
            ONLY_THE_PAGE,
        ),
        rule(
            "broken-resource",
            Severity::Error,
            &texts::BROKEN_RESOURCE,
            ONLY_THE_PAGE,
        ),
        rule(
            "heavy-image",
            Severity::Warning,
            &texts::HEAVY_IMAGE,
            &[Need::Limit(IMAGE_KB)],
        ),
        rule(
            "no-compression",
            Severity::Warning,
            &texts::NO_COMPRESSION,
            &[Need::Limit(UNCOMPRESSED_KB), Need::WholeSite],
        ),
        rule(
            "short-cache",
            Severity::Notice,
            &texts::SHORT_CACHE,
            &[Need::Limit(CACHE_DAYS), Need::WholeSite],
        ),
        rule(
            "no-store-page",
            Severity::Notice,
            &texts::NO_STORE_PAGE,
            &[Need::WholeSite],
        ),
        rule(
            "missing-hsts",
            Severity::Notice,
            &texts::MISSING_HSTS,
            ONLY_THE_PAGE,
        ),
    ],
    limits: &[IMAGE_KB, UNCOMPRESSED_KB, CACHE_DAYS],
    check,
};

pub(crate) const IMAGE_KB: Limit = Limit::new("image_kb", 500, Unit::Kilobytes);
/// Compressing less than this saves nothing: it already fits in one or two
/// packets.
pub(crate) const UNCOMPRESSED_KB: Limit = Limit::new("uncompressed_kb", 2, Unit::Kilobytes);
pub(crate) const CACHE_DAYS: Limit = Limit::new("cache_days", 7, Unit::Days);

/// Endings that browsers only open over HTTPS, without any header: they are
/// whole in the list that comes with them.
const ALWAYS_HTTPS: &[&str] = &[
    "app",
    "bank",
    "boo",
    "dad",
    "day",
    "dev",
    "esq",
    "foo",
    "ing",
    "insurance",
    "meme",
    "mov",
    "new",
    "nexus",
    "page",
    "phd",
    "prof",
    "rsvp",
    "zip",
];

/// Redirects followed to find the file at the end. Browsers give up at 20.
const MAX_HOPS: usize = 20;

/// The pages that use a file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsedBy {
    pub pages: usize,
    /// One of them.
    pub example: String,
}

impl UsedBy {
    /// What goes before the example.
    fn say(&self, lang: Lang) -> String {
        match (lang, self.pages) {
            (Lang::En, n) => format!("used by {}, e.g. ", plural(n, "page")),
            (Lang::Es, 1) => "se usa en 1 página: ".into(),
            (Lang::Es, n) => format!("se usa en {} páginas, por ejemplo ", lang.number(n)),
        }
    }
}

/// What a group of answers is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Page,
    Stylesheet,
    Script,
}

impl Kind {
    fn as_str(self) -> &'static str {
        match self {
            Kind::Page => "page",
            Kind::Stylesheet => "stylesheet",
            Kind::Script => "script",
        }
    }
}

/// Answers of one server with the same problem. It is told on the first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub kind: Kind,
    /// How many have it.
    pub affected: usize,
    /// How many of that kind the server has.
    pub total: usize,
    /// Some of the others that have it.
    pub others: Vec<String>,
}

/// Other URLs that are named in a finding about many.
pub(super) const OTHERS_MAX: usize = 2;

impl Group {
    fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        let count = match (lang, self.kind) {
            (Lang::En, Kind::Page) => plural(self.total, "page"),
            (Lang::En, Kind::Stylesheet) => plural(self.total, "style sheet"),
            (Lang::En, Kind::Script) => plural(self.total, "script"),
            (Lang::Es, Kind::Page) => cantidad(self.total, "página", "páginas"),
            (Lang::Es, Kind::Stylesheet) => cantidad(self.total, "hoja CSS", "hojas CSS"),
            (Lang::Es, Kind::Script) => cantidad(self.total, "script", "scripts"),
        };
        let of = match lang {
            Lang::En => "of",
            Lang::Es => "de",
        };
        let affected = lang.number(self.affected);
        let mut parts = vec![Part::Text(format!("{affected} {of} {count}"))];
        parts.extend(also(self.affected, &self.others, lang));
        parts
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Finding {
    MixedContent {
        mixed_content: usize,
    },
    Broken {
        resource: LoadKind,
        #[serde(flatten)]
        answer: Answer,
        /// Where its redirects end, which is who gives the answer.
        #[serde(deserialize_with = "present")]
        redirect_to: Option<String>,
        /// It answers 200, but with a web page.
        is_page: bool,
        /// The style sheet that names it, when no page does.
        #[serde(deserialize_with = "present")]
        stylesheet: Option<String>,
        used_by: UsedBy,
    },
    Heavy {
        bytes: u64,
        used_by: UsedBy,
    },
    // Before the next one, which has only a part of its fields: that is how
    // they are told apart when they are read back.
    Cache {
        /// Seconds that browsers can keep it. `None` when the server does not
        /// say.
        #[serde(deserialize_with = "present")]
        cached_for_secs: Option<u64>,
        #[serde(flatten)]
        group: Group,
    },
    Group(Group),
    Hsts {
        host: String,
        /// The header, when there is one and it turns HSTS off.
        #[serde(deserialize_with = "present")]
        header: Option<String>,
    },
}

/// `bytes` as people read them: "2.4 MB".
fn size(bytes: u64, lang: Lang) -> String {
    const KB: f64 = 1024.0;
    let kb = bytes as f64 / KB;
    if kb < KB {
        format!("{} KB", lang.number(kb.round() as u64))
    } else {
        format!("{} MB", lang.decimal(format!("{:.1}", kb / KB)))
    }
}

/// How long `seconds` are, in the largest unit that fits, rounded down: "10
/// minutes".
fn time(seconds: u64, lang: Lang) -> String {
    let (n, one, many, uno, varios) = match seconds {
        0..60 => (seconds, "second", "seconds", "segundo", "segundos"),
        60..3600 => (seconds / 60, "minute", "minutes", "minuto", "minutos"),
        3600..86_400 => (seconds / 3600, "hour", "hours", "hora", "horas"),
        _ => (seconds / 86_400, "day", "days", "día", "días"),
    };
    let (one, many) = match lang {
        Lang::En => (one, many),
        Lang::Es => (uno, varios),
    };
    format!("{} {}", lang.number(n), if n == 1 { one } else { many })
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        match self {
            Finding::MixedContent { mixed_content } => vec![Part::Text(match lang {
                Lang::En => plural(*mixed_content, "http:// resource"),
                Lang::Es => cantidad(*mixed_content, "recurso por HTTP", "recursos por HTTP"),
            })],
            Finding::Broken {
                resource,
                answer,
                redirect_to,
                is_page,
                stylesheet,
                used_by,
            } => {
                let name = match (lang, resource) {
                    (Lang::En, LoadKind::Stylesheet) => "style sheet",
                    (Lang::Es, LoadKind::Stylesheet) => "hoja CSS",
                    (_, LoadKind::Script) => "script",
                    (Lang::En, LoadKind::Font) => "font",
                    (Lang::Es, LoadKind::Font) => "fuente",
                };
                let mut parts = vec![Part::Text(format!("{name}: "))];
                if let Some(end) = redirect_to {
                    parts.push(Part::Text(match lang {
                        Lang::En => "redirects to ".into(),
                        Lang::Es => "redirige a ".into(),
                    }));
                    parts.push(Part::Url(end));
                    parts.push(Part::Text(", ".into()));
                }
                parts.push(Part::Text(match (lang, is_page) {
                    (Lang::En, true) => "a web page comes instead of the file".into(),
                    (Lang::Es, true) => "llega una página web en lugar del archivo".into(),
                    (_, false) => answer.say(lang),
                }));
                if let Some(stylesheet) = stylesheet {
                    parts.push(Part::Text(match lang {
                        Lang::En => "; named in ".into(),
                        Lang::Es => "; la pide ".into(),
                    }));
                    parts.push(Part::Url(stylesheet));
                }
                parts.push(Part::Text(format!("; {}", used_by.say(lang))));
                parts.push(Part::Url(&used_by.example));
                parts
            }
            Finding::Heavy { bytes, used_by } => vec![
                Part::Text(format!("{}; {}", size(*bytes, lang), used_by.say(lang))),
                Part::Url(&used_by.example),
            ],
            Finding::Group(group) => group.parts(lang),
            Finding::Cache {
                cached_for_secs,
                group,
            } => {
                let kept = match (lang, *cached_for_secs) {
                    (Lang::En, None) => "no cache time".into(),
                    (Lang::Es, None) => "sin tiempo de caché".into(),
                    (Lang::En, Some(0)) => "asked for again every time".into(),
                    (Lang::Es, Some(0)) => "se vuelve a pedir siempre".into(),
                    (Lang::En, Some(secs)) => format!("kept for {}", time(secs, lang)),
                    (Lang::Es, Some(secs)) => format!("se guarda {}", time(secs, lang)),
                };
                let mut parts = vec![Part::Text(format!("{kept}; "))];
                parts.extend(group.parts(lang));
                parts
            }
            Finding::Hsts { host, header } => vec![Part::Text(match (lang, header) {
                (Lang::En, None) => format!("{host} does not send it"),
                (Lang::Es, None) => format!("{host} no la envía"),
                (Lang::En, Some(header)) => format!("{host} turns it off: {header}"),
                (Lang::Es, Some(header)) => format!("{host} lo desactiva: {header}"),
            })],
        }
    }
}

fn check(site: &Site, issues: &mut Issues) {
    for (page, html) in site.html_pages() {
        if html.mixed_content > 0 {
            let mixed = Finding::MixedContent {
                mixed_content: html.mixed_content,
            };
            issues.add("mixed-content", &page.url, Detail::Resources(mixed));
        }
    }
    for page in &site.crawl.pages {
        if let Some(loaded) = &page.loaded
            && let Some(broken) = broken(site, page, loaded)
        {
            issues.add("broken-resource", &page.url, Detail::Resources(broken));
        }
    }
    check_images(site, issues);
    check_servers(site, issues);
    check_hsts(site, issues);
}

/// What is wrong with a file that some page loads, if it does not get there.
fn broken(site: &Site, page: &Page, loaded: &Loaded) -> Option<Finding> {
    let mut end = page;
    for _ in 0..MAX_HOPS {
        if !end.is_redirect() {
            break;
        }
        // One that was not requested, such as that of another site.
        end = site.by_url.get(end.redirect_to.as_deref()?)?;
    }
    let is_page = end.status == Some(200) && end.is_type("text/html");
    if !end.is_broken() && !is_page {
        return None;
    }
    Some(Finding::Broken {
        resource: loaded.kind,
        answer: Answer::of(end),
        redirect_to: (end.url != page.url).then(|| end.url.clone()),
        is_page,
        stylesheet: loaded.stylesheet.clone(),
        used_by: UsedBy {
            pages: loaded.pages,
            example: loaded.example.clone(),
        },
    })
}

/// The URLs that are in the crawl only because a page loads them, or because
/// one of those redirects to them. If they fail, [`broken`] tells it, and the
/// rules about pages and links do not.
pub(super) fn only_loaded<'a>(site: &Site<'a>) -> HashSet<&'a str> {
    let (loaded, others): (Vec<&Page>, Vec<&Page>) = site.crawl.pages.iter().partition(|page| {
        page.loaded.is_some() && !page.in_sitemap && site.inlinks(&page.url).is_empty()
    });
    let mut only: HashSet<&str> = loaded.iter().map(|page| page.url.as_str()).collect();
    let ends = |from: Vec<&'a Page>| {
        let mut ends = HashSet::new();
        for page in from {
            let mut next = page.redirect_to.as_deref();
            while let Some(url) = next.filter(|url| ends.insert(*url)) {
                next = site.by_url.get(url).and_then(|p| p.redirect_to.as_deref());
            }
        }
        ends
    };
    let reached = |page: &&Page| page.in_sitemap || !site.inlinks(&page.url).is_empty();
    only.extend(ends(loaded));
    // The ones that are there for some other reason too.
    let others: Vec<&Page> = others.into_iter().filter(reached).collect();
    for page in &others {
        only.remove(page.url.as_str());
    }
    for url in ends(others) {
        only.remove(url);
    }
    only
}

fn check_images(site: &Site, issues: &mut Issues) {
    let most = site.limits.get(&IMAGE_KB).saturating_mul(1024);
    let ok = |page: &&Page| page.status == Some(200) && page.is_type("image/");
    for page in site.crawl.pages.iter().filter(ok) {
        let bytes = page.transferred_bytes.or(page.size_bytes).unwrap_or(0);
        if bytes <= most {
            continue;
        }
        // One that is only linked is there for whoever wants to open it.
        let shown = site.inlinks(&page.url).iter();
        let pages: HashSet<&str> = shown
            .filter(|edge| edge.kind == LinkKind::Image)
            .map(|edge| edge.from.as_str())
            .collect();
        if let Some(example) = pages.iter().min() {
            let used_by = UsedBy {
                pages: pages.len(),
                example: example.to_string(),
            };
            let heavy = Finding::Heavy { bytes, used_by };
            issues.add("heavy-image", &page.url, Detail::Resources(heavy));
        }
    }
}

/// The answers of one kind that a server gives, and the ones that have the
/// problem that each rule looks for.
#[derive(Default)]
struct Answers<'a> {
    total: usize,
    uncompressed: Vec<&'a Page>,
    short_cache: Vec<&'a Page>,
    no_store: Vec<&'a Page>,
}

/// The finding about `affected`, and the page it is told on.
fn group<'a>(kind: Kind, total: usize, affected: &[&'a Page]) -> Option<(&'a Page, Group)> {
    let (first, others) = affected.split_first()?;
    let others = others.iter().take(OTHERS_MAX);
    let group = Group {
        kind,
        affected: affected.len(),
        total,
        others: others.map(|page| page.url.clone()).collect(),
    };
    Some((first, group))
}

fn check_servers(site: &Site, issues: &mut Issues) {
    let least = site.limits.get(&UNCOMPRESSED_KB).saturating_mul(1024);
    let days = site.limits.get(&CACHE_DAYS).saturating_mul(86_400);
    let mut servers: BTreeMap<(String, Kind), Answers> = BTreeMap::new();
    for page in &site.crawl.pages {
        let kind = match page.loaded.as_ref().map(|loaded| loaded.kind) {
            _ if !page.internal || page.status != Some(200) => continue,
            _ if page.html.is_some() => Kind::Page,
            // The ones that are a web page are broken, and told as that.
            _ if page.is_type("text/html") => continue,
            Some(LoadKind::Stylesheet) => Kind::Stylesheet,
            Some(LoadKind::Script) => Kind::Script,
            _ => continue,
        };
        // Nobody sets up the server of their own computer for this.
        let Some(host) = remote_host(&page.url) else {
            continue;
        };
        let answers = servers.entry((host, kind)).or_default();
        answers.total += 1;
        if page.content_encoding.is_none() && page.size_bytes.is_some_and(|size| size >= least) {
            answers.uncompressed.push(page);
        }
        if kind == Kind::Page {
            let control = page.cache_control.as_deref().unwrap_or_default();
            if headers::cache_says(control, "no-store") && page.indexability().0 {
                answers.no_store.push(page);
            }
        } else if page.cached_for_secs.is_none_or(|secs| secs < days) {
            answers.short_cache.push(page);
        }
    }

    for ((host, kind), mut answers) in servers {
        let about = format!("{host} {}", kind.as_str());
        let about = Some(about.as_str());
        // The heaviest first: it is where there is most to gain.
        answers
            .uncompressed
            .sort_by(|a, b| (b.size_bytes, &a.url).cmp(&(a.size_bytes, &b.url)));
        // And the ones that are kept for the shortest time.
        let kept = |page: &Page| page.cached_for_secs.unwrap_or(0);
        answers
            .short_cache
            .sort_by(|a, b| (kept(a), &a.url).cmp(&(kept(b), &b.url)));
        answers.no_store.sort_by(|a, b| a.url.cmp(&b.url));

        let total = answers.total;
        if let Some((page, group)) = group(kind, total, &answers.uncompressed) {
            let found = Detail::Resources(Finding::Group(group));
            issues.add_about("no-compression", about, &page.url, found);
        }
        if let Some((page, group)) = group(kind, total, &answers.short_cache) {
            let cached_for_secs = page.cached_for_secs;
            let found = Finding::Cache {
                cached_for_secs,
                group,
            };
            issues.add_about("short-cache", about, &page.url, Detail::Resources(found));
        }
        if let Some((page, group)) = group(kind, total, &answers.no_store) {
            let found = Detail::Resources(Finding::Group(group));
            issues.add_about("no-store-page", about, &page.url, found);
        }
    }
}

/// The host of `url`, unless it is this computer.
fn remote_host(url: &str) -> Option<String> {
    let url = Url::parse(url).ok().filter(|url| !urls::is_loopback(url))?;
    Some(url.host_str()?.to_string())
}

fn check_hsts(site: &Site, issues: &mut Issues) {
    // The page of each host that is closest to the start page.
    let mut hosts: BTreeMap<String, (u32, &str)> = BTreeMap::new();
    for (page, _) in site.html_pages() {
        if page.url.starts_with("https://")
            && let Some(host) = remote_host(&page.url)
        {
            let place = (page.depth.unwrap_or(u32::MAX), page.url.as_str());
            let first = hosts.entry(host).or_insert(place);
            *first = place.min(*first);
        }
    }
    let sent = &site.crawl.hsts;
    for (host, (_, url)) in hosts {
        // An IP address cannot have it.
        let labels: Vec<&str> = host.split('.').collect();
        let ending = labels.last().copied().unwrap_or_default();
        if ending.parse::<u8>().is_ok() || host.starts_with('[') || ALWAYS_HTTPS.contains(&ending) {
            continue;
        }
        let covered = (1..labels.len()).any(|i| {
            let above = sent.get(&labels[i..].join("."));
            above.is_some_and(|value| matches!(headers::hsts(value), (1.., true)))
        });
        let header = sent.get(&host);
        let on = header.is_some_and(|value| headers::hsts(value).0 > 0);
        if !on && !covered {
            let missing = Finding::Hsts {
                host: host.clone(),
                header: header.cloned(),
            };
            let missing = Detail::Resources(missing);
            issues.add_about("missing-hsts", Some(&host), url, missing);
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::testing::*;
    use crate::checks::{Issue, analyze};
    use crate::model::Edge;

    const HOME: &str = "https://a.com/";

    fn used_by(pages: usize) -> UsedBy {
        UsedBy {
            pages,
            example: HOME.into(),
        }
    }

    #[test]
    fn findings() {
        let mixed = |mixed_content| Detail::Resources(Finding::MixedContent { mixed_content });
        let heavy = |bytes, pages| {
            let used_by = used_by(pages);
            Detail::Resources(Finding::Heavy { bytes, used_by })
        };
        let hsts = |header: Option<&str>| {
            Detail::Resources(Finding::Hsts {
                host: "a.com".into(),
                header: header.map(String::from),
            })
        };
        assert_said(&[
            (
                mixed(1),
                "1 http:// resource",
                "1 recurso por HTTP",
                json!({"mixed_content": 1}),
            ),
            (
                mixed(2),
                "2 http:// resources",
                "2 recursos por HTTP",
                json!({"mixed_content": 2}),
            ),
            (
                heavy(700 * 1024, 1),
                "700 KB; used by 1 page, e.g. https://a.com/",
                "700 KB; se usa en 1 página: https://a.com/",
                json!({"bytes": 716_800, "used_by": {"pages": 1, "example": HOME}}),
            ),
            (
                heavy(2_516_582, 12),
                "2.4 MB; used by 12 pages, e.g. https://a.com/",
                "2,4 MB; se usa en 12 páginas, por ejemplo https://a.com/",
                json!({"bytes": 2_516_582, "used_by": {"pages": 12, "example": HOME}}),
            ),
            (
                hsts(None),
                "a.com does not send it",
                "a.com no la envía",
                json!({"host": "a.com", "header": null}),
            ),
            (
                hsts(Some("max-age=0")),
                "a.com turns it off: max-age=0",
                "a.com lo desactiva: max-age=0",
                json!({"host": "a.com", "header": "max-age=0"}),
            ),
        ]);
    }

    #[test]
    fn what_is_said_of_a_broken_resource() {
        let broken =
            |resource, status, error: Option<&str>, to: Option<&str>, sheet: Option<&str>| {
                Detail::Resources(Finding::Broken {
                    resource,
                    answer: Answer {
                        status,
                        error: error.map(String::from),
                        blocked_by_robots: false,
                    },
                    redirect_to: to.map(String::from),
                    is_page: status == Some(200),
                    stylesheet: sheet.map(String::from),
                    used_by: used_by(3),
                })
            };
        let json = |resource: &str,
                    status: Option<u16>,
                    error: Option<&str>,
                    to: Option<&str>,
                    sheet: Option<&str>| {
            json!({
                "resource": resource, "status": status, "error": error,
                "blocked_by_robots": false, "redirect_to": to,
                "is_page": status == Some(200), "stylesheet": sheet,
                "used_by": {"pages": 3, "example": HOME},
            })
        };
        let new = Some("https://a.com/new.css");
        let sheet = Some("https://a.com/x.css");
        assert_said(&[
            (
                broken(LoadKind::Script, Some(404), None, None, None),
                "script: 404; used by 3 pages, e.g. https://a.com/",
                "script: responde 404; se usa en 3 páginas, por ejemplo https://a.com/",
                json("script", Some(404), None, None, None),
            ),
            (
                broken(LoadKind::Stylesheet, Some(200), None, new, None),
                "style sheet: redirects to https://a.com/new.css, a web page comes instead of \
                 the file; used by 3 pages, e.g. https://a.com/",
                "hoja CSS: redirige a https://a.com/new.css, llega una página web en lugar del \
                 archivo; se usa en 3 páginas, por ejemplo https://a.com/",
                json("stylesheet", Some(200), None, new, None),
            ),
            (
                broken(LoadKind::Font, None, Some("timed out"), None, sheet),
                "font: timed out; named in https://a.com/x.css; used by 3 pages, \
                 e.g. https://a.com/",
                "fuente: no responde: se agotó el tiempo de espera; la pide https://a.com/x.css; \
                 se usa en 3 páginas, por ejemplo https://a.com/",
                json("font", None, Some("timed out"), None, sheet),
            ),
        ]);
    }

    #[test]
    fn what_is_said_of_a_group() {
        let group = |kind, affected, total, others: &[&str]| Group {
            kind,
            affected,
            total,
            others: others.iter().map(ToString::to_string).collect(),
        };
        let all = |group| Detail::Resources(Finding::Group(group));
        let cache = |cached_for_secs, group| {
            Detail::Resources(Finding::Cache {
                cached_for_secs,
                group,
            })
        };
        let (b, c) = ("https://a.com/b", "https://a.com/c");
        assert_said(&[
            (
                all(group(Kind::Page, 1, 1, &[])),
                "1 of 1 page",
                "1 de 1 página",
                json!({"kind": "page", "affected": 1, "total": 1, "others": []}),
            ),
            (
                all(group(Kind::Script, 2, 14, &[b])),
                "2 of 14 scripts; also https://a.com/b",
                "2 de 14 scripts; también https://a.com/b",
                json!({"kind": "script", "affected": 2, "total": 14, "others": [b]}),
            ),
            (
                all(group(Kind::Stylesheet, 3, 3, &[b, c])),
                "3 of 3 style sheets; also https://a.com/b and https://a.com/c",
                "3 de 3 hojas CSS; también https://a.com/b y https://a.com/c",
                json!({"kind": "stylesheet", "affected": 3, "total": 3, "others": [b, c]}),
            ),
            (
                all(group(Kind::Page, 12_312, 12_400, &[b, c])),
                "12312 of 12400 pages; also https://a.com/b, https://a.com/c and 12309 more",
                "12.312 de 12.400 páginas; también https://a.com/b, https://a.com/c y 12.309 más",
                json!({"kind": "page", "affected": 12_312, "total": 12_400, "others": [b, c]}),
            ),
            (
                cache(None, group(Kind::Script, 1, 4, &[])),
                "no cache time; 1 of 4 scripts",
                "sin tiempo de caché; 1 de 4 scripts",
                json!({
                    "cached_for_secs": null, "kind": "script", "affected": 1, "total": 4,
                    "others": []
                }),
            ),
            (
                cache(Some(0), group(Kind::Script, 1, 4, &[])),
                "asked for again every time; 1 of 4 scripts",
                "se vuelve a pedir siempre; 1 de 4 scripts",
                json!({
                    "cached_for_secs": 0, "kind": "script", "affected": 1, "total": 4,
                    "others": []
                }),
            ),
            (
                cache(Some(86_400), group(Kind::Script, 1, 4, &[])),
                "kept for 1 day; 1 of 4 scripts",
                "se guarda 1 día; 1 de 4 scripts",
                json!({
                    "cached_for_secs": 86_400, "kind": "script", "affected": 1, "total": 4,
                    "others": []
                }),
            ),
        ]);
        for (seconds, en, es) in [
            (45, "45 seconds", "45 segundos"),
            (600, "10 minutes", "10 minutos"),
            (3600, "1 hour", "1 hora"),
            (14_400, "4 hours", "4 horas"),
            (518_400, "6 days", "6 días"),
        ] {
            assert_eq!(time(seconds, Lang::En), en);
            assert_eq!(time(seconds, Lang::Es), es);
        }
    }

    /// A file that three pages load, with nothing to report.
    fn file(url: &str, kind: LoadKind) -> Page {
        let content_type = match kind {
            LoadKind::Stylesheet => "text/css",
            LoadKind::Script => "text/javascript",
            LoadKind::Font => "font/woff2",
        };
        Page {
            content_type: Some(content_type.into()),
            size_bytes: Some(50_000),
            content_encoding: Some("br".into()),
            cached_for_secs: Some(31_536_000),
            loaded: Some(Loaded {
                kind,
                pages: 3,
                example: HOME.into(),
                stylesheet: None,
            }),
            ..status(url, 200)
        }
    }

    fn told(issues: &[Issue]) -> Vec<(&str, &str, &str)> {
        let told = issues.iter();
        told.map(|i| (&*i.code, i.url.as_str(), i.detail.as_str()))
            .collect()
    }

    fn judged(pages: Vec<Page>, edges: Vec<Edge>) -> Vec<Issue> {
        analyze(&crawl(pages, edges))
    }

    #[test]
    fn a_broken_resource_is_told_once_and_only_here() {
        let (css, js, font) = (
            "https://a.com/gone.css",
            "https://a.com/old.js",
            "https://a.com/f.woff2",
        );
        let js_end = "https://a.com/new.js";
        let failed = |url: &str, kind, status| Page {
            status,
            error: status.is_none().then(|| "timed out".into()),
            size_bytes: None,
            ..file(url, kind)
        };
        let mut moved = failed(js, LoadKind::Script, Some(301));
        moved.redirect_to = Some(js_end.into());
        let mut blocked = failed("https://a.com/private.js", LoadKind::Script, None);
        blocked.error = None;
        blocked.blocked_by_robots = true;
        let mut elsewhere = failed("https://a.com/cdn.js", LoadKind::Script, Some(302));
        elsewhere.redirect_to = Some("https://cdn.com/x.js".into());
        let mut soft = file("https://a.com/soft.js", LoadKind::Script);
        soft.content_type = Some("text/html; charset=utf-8".into());
        let pages = vec![
            good(HOME),
            failed(css, LoadKind::Stylesheet, Some(404)),
            moved,
            status(js_end, 500),
            failed(font, LoadKind::Font, None),
            file("https://a.com/fine.js", LoadKind::Script),
            blocked,
            elsewhere,
            soft,
        ];
        let used = "used by 3 pages, e.g. https://a.com/";
        let expected = [
            (font, format!("font: timed out; {used}")),
            (css, format!("style sheet: 404; {used}")),
            (js, format!("script: redirects to {js_end}, 500; {used}")),
            (
                "https://a.com/soft.js",
                format!("script: a web page comes instead of the file; {used}"),
            ),
        ];
        let issues = judged(pages.clone(), vec![]);
        let expected: Vec<_> = expected
            .iter()
            .map(|(url, detail)| ("broken-resource", *url, detail.as_str()))
            .collect();
        assert_eq!(told(&issues), expected);

        // If a page also links to it, that link is broken too.
        let issues = judged(pages, vec![link(HOME, js), link(HOME, font)]);
        assert_eq!(codes(&issues, js_end), ["broken-page"]);
        assert_eq!(codes(&issues, font), ["fetch-error", "broken-resource"]);
        assert_eq!(codes(&issues, css), ["broken-resource"]);
    }

    #[test]
    fn heavy_images() {
        let image = |url: &str, bytes| Page {
            content_type: Some("image/jpeg".into()),
            size_bytes: Some(bytes),
            ..status(url, 200)
        };
        let shown = |from, to| Edge {
            kind: LinkKind::Image,
            ..link(from, to)
        };
        let (big, linked) = ("https://a.com/big.jpg", "https://a.com/print.jpg");
        let mut drawing = image("https://a.com/map.svg", 900 * 1024);
        drawing.transferred_bytes = Some(200 * 1024);
        let mut crawl = crawl(
            vec![
                good(HOME),
                good("https://a.com/b"),
                image(big, 500 * 1024 + 1),
                image("https://a.com/ok.jpg", 500 * 1024),
                image(linked, 5_000_000),
                drawing,
            ],
            vec![
                shown("https://a.com/b", big),
                shown(HOME, big),
                link(HOME, big),
                shown(HOME, "https://a.com/ok.jpg"),
                link(HOME, linked),
                shown(HOME, "https://a.com/map.svg"),
            ],
        );
        assert_eq!(
            told(&analyze(&crawl)),
            [(
                "heavy-image",
                big,
                "500 KB; used by 2 pages, e.g. https://a.com/"
            )]
        );
        crawl.settings.limits.set(&IMAGE_KB, 1000);
        assert!(analyze(&crawl).is_empty());
    }

    #[test]
    fn a_server_is_told_once_for_each_kind_of_file() {
        let plain = |url: &str, kind, size| Page {
            content_encoding: None,
            size_bytes: Some(size),
            ..file(url, kind)
        };
        let page = |url: &str, size| Page {
            size_bytes: Some(size),
            ..good(url)
        };
        let pages = |host: &str| {
            let at = |path: &str| format!("https://{host}/{path}");
            let mut kept = file(&at("d.js"), LoadKind::Script);
            kept.cached_for_secs = Some(600);
            vec![
                page(&at(""), 9000),
                page(&at("b"), 9000),
                page(&at("c"), 20_000),
                page(&at("small"), 2047),
                plain(&at("a.js"), LoadKind::Script, 2048),
                plain(&at("tiny.js"), LoadKind::Script, 100),
                kept,
                // Already compressed by itself.
                plain(&at("f.woff2"), LoadKind::Font, 90_000),
            ]
        };
        assert_eq!(
            told(&judged(pages("a.com"), vec![])),
            [
                ("no-compression", "https://a.com/a.js", "1 of 3 scripts"),
                (
                    "no-compression",
                    "https://a.com/c",
                    "3 of 4 pages; also https://a.com/ and https://a.com/b"
                ),
                (
                    "short-cache",
                    "https://a.com/d.js",
                    "kept for 10 minutes; 1 of 3 scripts"
                ),
            ]
        );
        assert!(judged(pages("localhost"), vec![]).is_empty());
        // What is on other sites is not this site's to fix.
        let mut other = plain("https://cdn.com/x.js", LoadKind::Script, 90_000);
        other.internal = false;
        assert!(judged(vec![other], vec![]).is_empty());
    }

    /// The next crawl can tell it on another page, and it is the same problem.
    #[test]
    fn what_is_told_of_a_server_is_about_the_server() {
        let keys = |first: &str| -> Vec<(String, String)> {
            let page = |url: &str| Page {
                size_bytes: Some(9000),
                cache_control: Some("no-store".into()),
                ..good(url)
            };
            let mut script = file(first, LoadKind::Script);
            script.url += ".js";
            script.cached_for_secs = Some(0);
            script.content_encoding = None;
            let mut crawl = crawl(vec![page(first), page("https://a.com/z"), script], vec![]);
            crawl.hsts.clear();
            let of = |issue: &Issue| {
                assert!(issue.url.starts_with(first), "{issue:?}");
                (issue.code.to_string(), issue.key().to_string())
            };
            analyze(&crawl).iter().map(of).collect()
        };
        let expected = [
            ("no-compression", "a.com page"),
            ("no-compression", "a.com script"),
            ("short-cache", "a.com script"),
            ("no-store-page", "a.com page"),
            ("missing-hsts", "a.com"),
        ];
        let mut expected = expected.map(|(code, key)| (code.to_string(), key.to_string()));
        expected.sort();
        for first in ["https://a.com/a", "https://a.com/b"] {
            let mut keys = keys(first);
            keys.sort();
            assert_eq!(keys, expected);
        }
    }

    #[test]
    fn pages_that_browsers_cannot_keep() {
        let private = |url: &str| Page {
            cache_control: Some("no-store, no-cache, must-revalidate".into()),
            cached_for_secs: Some(0),
            ..good(url)
        };
        // The basket is not for search engines, and is right.
        let mut basket = private("https://a.com/basket");
        basket.x_robots_tag = Some("noindex".into());
        let mut normal = good("https://a.com/normal");
        normal.cache_control = Some("no-cache".into());
        let issues = judged(vec![private(HOME), basket, normal], vec![]);
        let found = ("no-store-page", HOME, "1 of 3 pages");
        assert!(told(&issues).contains(&found), "{issues:?}");
        let codes = issues.iter().filter(|issue| issue.code == "no-store-page");
        assert_eq!(codes.count(), 1);
        assert!(judged(vec![private("http://localhost/")], vec![]).is_empty());
    }

    #[test]
    fn hsts_is_told_once_for_each_host() {
        let found = |urls: &[&str], sent: &[(&str, &str)]| -> Vec<(String, String)> {
            let mut crawl = crawl(urls.iter().map(|url| good(url)).collect(), vec![]);
            crawl.hsts.clear();
            for (host, value) in sent {
                crawl.hsts.insert(host.to_string(), value.to_string());
            }
            let issues = analyze(&crawl).into_iter();
            issues
                .filter(|issue| issue.code == "missing-hsts")
                .map(|issue| (issue.url, issue.detail))
                .collect()
        };
        let missing = |url: &str, detail: &str| (url.to_string(), detail.to_string());
        let site = [HOME, "https://a.com/b", "https://blog.a.com/"];
        assert_eq!(
            found(&site, &[]),
            [
                missing(HOME, "a.com does not send it"),
                missing("https://blog.a.com/", "blog.a.com does not send it"),
            ]
        );
        assert_eq!(
            found(
                &site,
                &[("a.com", "max-age=600"), ("blog.a.com", "max-age=0")]
            ),
            [missing(
                "https://blog.a.com/",
                "blog.a.com turns it off: max-age=0"
            )]
        );
        assert!(found(&site, &[("a.com", "max-age=600; includeSubDomains")]).is_empty());
        for url in [
            "http://a.com/",
            "https://localhost/",
            "https://192.168.1.10/",
            "https://a.dev/",
        ] {
            assert!(found(&[url], &[]).is_empty(), "{url}");
        }
    }
}
