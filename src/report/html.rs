//! `report.html`: the crawl as one page that opens offline.
//!
//! The page is `assets/report.html`, with its style, its script, the words of
//! one language (`assets/en.js`, `assets/es.js`) and the data put in the places
//! marked `{{like_this}}`, as [`super::page`] says. The script draws everything
//! from the data.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::io::{self, Write};

use serde::Serialize;

use super::Summary;
use super::page::{self, CSS, Piece, clip, clipped, is_false, is_zero, pieces};
use crate::BRAND;
use crate::checks::links::DEEP_CLICKS;
use crate::checks::metadata::{DESCRIPTION_MAX, DESCRIPTION_MIN, TITLE_MAX, TITLE_MIN};
use crate::checks::responses::SLOW_MS;
use crate::checks::{Issue, Rule, rule_for, rules_in};
use crate::config::{LIST_FILE, Mode, Settings};
use crate::config_file::CONFIG_FILE;
use crate::detail::failure;
use crate::explanations::{Lang, explanation_for, title_for};
use crate::model::{
    CrawlResult, HreflangSource, HtmlData, LinkKind, LoadKind, Page, RobotsInfo, SitemapFile,
};
use crate::own_headers::HEADERS_FILE;
use crate::saved::Saved;

const PAGE: &str = include_str!("assets/report.html");
const SCRIPT: &str = include_str!("assets/report.js");

/// Version of the shape of the embedded data.
const DATA_VERSION: u32 = 1;
/// Linking pages listed for each URL (the count is always exact).
const INLINKS_MAX: usize = 12;
/// hreflang entries listed for each page.
const HREFLANG_MAX: usize = 100;
/// Pages listed of the ones that name a URL in their hreflang.
const NAMED_BY_MAX: usize = 12;
/// Main headings listed for each page.
const H1_MAX: usize = 10;
/// Values listed of each field that was extracted.
const EXTRACTED_MAX: usize = 10;

/// The words of the report in one language.
fn words(lang: Lang) -> &'static str {
    match lang {
        Lang::En => include_str!("assets/en.js"),
        Lang::Es => include_str!("assets/es.js"),
    }
}

/// Write the report of a crawl to `out`.
pub fn write(out: &mut impl Write, saved: &Saved, lang: Lang) -> io::Result<()> {
    page::fill(out, PAGE, lang, |marker, out| match marker {
        "css" => out.write_all(CSS.as_bytes()),
        "text" => out.write_all(words(lang).as_bytes()),
        "script" => out.write_all(SCRIPT.as_bytes()),
        "data" => page::write_data(out, &Data::new(saved, lang)),
        _ => unreachable!("unknown marker {marker}"),
    })
}

/// The data of the report on its own, for whoever draws it in another way. It
/// also has the rules that could not look.
pub fn write_data(out: &mut impl Write, saved: &Saved, lang: Lang) -> io::Result<()> {
    let mut data = Data::new(saved, lang);
    let limits = &saved.crawl.settings.limits;
    let not_run = saved.rules.not_run.iter().map(|code| {
        let rule = rule_for(code);
        let (severity, title) = rule.map_or(("", code.clone()), |rule| {
            (rule.severity.as_str(), title_for(rule, lang, limits))
        });
        [code.clone(), severity.into(), title]
    });
    data.not_run = Some(not_run.collect());
    page::write_data(out, &data)
}

// ---------------------------------------------------------------- the data
//
// The keys are short, and the ones whose value says nothing (null, false,
// empty, zero where zero is the usual case) are left out: that is what keeps
// 10,000 URLs in about 5 MB. A URL of the crawl is named by its position in
// `pages`.

#[derive(Serialize)]
struct Data<'a> {
    v: u32,
    tool: &'static str,
    version: &'a str,
    seed: &'a str,
    started: &'a str,
    command: String,
    /// The name of the settings file that `command` needs, and what it says.
    #[serde(skip_serializing_if = "Option::is_none")]
    config: Option<[&'a str; 2]>,
    /// The other files that `command` needs: a list of URLs and one of headers.
    #[serde(skip_serializing_if = "Option::is_none")]
    list_file: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    headers_file: Option<&'static str>,
    settings: &'a Settings,
    /// Seconds.
    duration: f64,
    truncated: bool,
    interrupted: bool,
    robots: Option<&'a RobotsInfo>,
    sitemaps: Cow<'a, [SitemapFile]>,
    sitemap_urls: usize,
    summary: Summary,
    limits: Limits,
    /// Code, severity, title, what it means, why it matters, how to fix it. Only
    /// the rules that ran.
    rules: Vec<[Cow<'a, str>; 6]>,
    /// Code, severity and title of the ones that could not look. Not in the
    /// report.
    #[serde(skip_serializing_if = "Option::is_none")]
    not_run: Option<Vec<[Cow<'a, str>; 3]>>,
    pages: Vec<PageRow<'a>>,
    issues: Vec<IssueRow<'a>>,
}

/// The limits of the oldest checks, which the report explains apart. Any other
/// is said in the texts of its rule.
#[derive(Serialize)]
struct Limits {
    title: [u64; 2],
    description: [u64; 2],
    slow_ms: u64,
    deep_clicks: u64,
}

/// A URL: its position in `pages`, or itself when it is not one of them.
#[derive(Serialize)]
#[serde(untagged)]
enum Target<'a> {
    Page(usize),
    Url(&'a str),
}

#[derive(Serialize)]
struct PageRow<'a> {
    /// The URL.
    u: &'a str,
    /// It is on another site.
    #[serde(skip_serializing_if = "is_false")]
    x: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    s: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    e: Option<Cow<'a, str>>,
    /// Content type, without its parameters.
    #[serde(skip_serializing_if = "Option::is_none")]
    ct: Option<Cow<'a, str>>,
    /// Where it redirects.
    #[serde(skip_serializing_if = "Option::is_none")]
    r: Option<Target<'a>>,
    /// Clicks from the start page.
    #[serde(skip_serializing_if = "Option::is_none")]
    d: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ms: Option<u64>,
    /// Size in bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    b: Option<u64>,
    /// How it was compressed, and the bytes that travelled then.
    #[serde(skip_serializing_if = "Option::is_none")]
    z: Option<Cow<'a, str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    zb: Option<u64>,
    /// Cache-Control.
    #[serde(skip_serializing_if = "Option::is_none")]
    cc: Option<Cow<'a, str>>,
    /// Canonicals in the HTTP header.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    ch: Vec<CanonicalRef<'a>>,
    /// Who loads it, when it is a style sheet, a script or a font.
    #[serde(skip_serializing_if = "Option::is_none")]
    lo: Option<LoadedRow<'a>>,
    /// Blocked by robots.txt.
    #[serde(skip_serializing_if = "is_false")]
    rb: bool,
    /// In the sitemap.
    #[serde(skip_serializing_if = "is_false")]
    sm: bool,
    /// X-Robots-Tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    xr: Option<Cow<'a, str>>,
    /// Indexable, and the reason when it is not.
    #[serde(skip_serializing_if = "is_false")]
    ix: bool,
    #[serde(skip_serializing_if = "str::is_empty")]
    why: &'static str,
    /// How many pages link to it, and the first ones.
    #[serde(skip_serializing_if = "is_zero")]
    n: usize,
    /// Link score. Only for pages that were read.
    #[serde(skip_serializing_if = "Option::is_none")]
    ls: Option<f64>,
    #[serde(rename = "in", skip_serializing_if = "Vec::is_empty")]
    inlinks: Vec<Inlink<'a>>,
    /// A page one click closer to the start that links here, or the URL that
    /// redirects here.
    #[serde(skip_serializing_if = "Option::is_none")]
    via: Option<usize>,
    /// Its versions in other languages, and how many there are when some are
    /// left out.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    hl: Vec<Alternate<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hln: Option<usize>,
    /// The other pages that name this URL as one of theirs, and how many there
    /// are when some are left out.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    hb: Vec<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hbn: Option<usize>,
    /// What each field of `settings.extract` found.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    xt: Vec<Option<Values<'a>>>,
    /// Only for pages that were read.
    #[serde(skip_serializing_if = "Option::is_none")]
    h: Option<HtmlRow<'a>>,
}

/// The first values of a field, and how many there are. `None` in its place
/// means that it took too long.
#[derive(Serialize)]
struct Values<'a>(Vec<Cow<'a, str>>, usize);

#[derive(Serialize)]
struct LoadedRow<'a> {
    kind: LoadKind,
    /// How many pages load it, and one of them.
    n: usize,
    eg: Target<'a>,
    /// The style sheet that names it, when no page does.
    #[serde(skip_serializing_if = "Option::is_none")]
    css: Option<Target<'a>>,
}

/// Page, link text, 1 when it is an image, 1 when it is nofollow.
#[derive(Serialize, Clone)]
struct Inlink<'a>(usize, Cow<'a, str>, u8, u8);

/// hreflang code, URL and where it is said: 1 for the HTML, 2 for the HTTP
/// header, 4 for the sitemap, or their sum.
#[derive(Serialize)]
struct Alternate<'a>(Cow<'a, str>, Target<'a>, u8);

#[derive(Serialize)]
struct HtmlRow<'a> {
    /// Title, its length when it comes cut and the number of tags when there
    /// are several. The same for the description.
    #[serde(skip_serializing_if = "Option::is_none")]
    t: Option<Cow<'a, str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tl: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tn: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ds: Option<Cow<'a, str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    dl: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    dn: Option<usize>,
    /// Meta robots.
    #[serde(skip_serializing_if = "Option::is_none")]
    mr: Option<Cow<'a, str>>,
    /// Canonical, and the number of tags when there are several.
    #[serde(skip_serializing_if = "Option::is_none")]
    c: Option<CanonicalRef<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cn: Option<usize>,
    /// Main headings, and how many there are when some are left out.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    h1: Vec<Cow<'a, str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hn: Option<usize>,
    /// Number of `<h2>`.
    #[serde(skip_serializing_if = "is_zero")]
    h2: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    lang: Option<Cow<'a, str>>,
    /// Meta refresh: how many seconds it waits and where it goes.
    #[serde(skip_serializing_if = "Option::is_none")]
    rf: Option<(u32, Target<'a>)>,
    /// 0 when there is no viewport.
    #[serde(skip_serializing_if = "Option::is_none")]
    vp: Option<u8>,
    /// Words.
    w: usize,
    #[serde(skip_serializing_if = "is_zero")]
    img: usize,
    /// Images without alt.
    #[serde(skip_serializing_if = "is_zero")]
    alt: usize,
    /// JSON-LD blocks, the ones that cannot be read and the ones that were not
    /// checked.
    #[serde(skip_serializing_if = "is_zero")]
    ld: usize,
    #[serde(skip_serializing_if = "is_zero")]
    lx: usize,
    #[serde(skip_serializing_if = "is_zero")]
    lu: usize,
    /// The types in them.
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    lt: &'a [String],
    #[serde(skip_serializing_if = "is_false")]
    og: bool,
    /// Insecure resources.
    #[serde(skip_serializing_if = "is_zero")]
    mx: usize,
    /// Links to this site and to others.
    #[serde(skip_serializing_if = "is_zero")]
    li: usize,
    #[serde(skip_serializing_if = "is_zero")]
    le: usize,
}

/// 1 when the canonical is the page itself.
#[derive(Serialize)]
#[serde(untagged)]
enum CanonicalRef<'a> {
    Itself(u8),
    Url(&'a str),
}

/// Rule, page (or -1), detail and, when it is not about one of the pages, the
/// URL.
#[derive(Serialize)]
#[serde(untagged)]
enum IssueRow<'a> {
    OnPage(usize, usize, Vec<Piece<'a>>),
    Elsewhere(usize, i8, Vec<Piece<'a>>, &'a str),
}

impl<'a> Data<'a> {
    fn new(saved: &'a Saved, lang: Lang) -> Self {
        let crawl: &CrawlResult = &saved.crawl;
        let issues: &[Issue] = &saved.issues;
        let index: HashMap<&str, usize> = crawl
            .pages
            .iter()
            .enumerate()
            .map(|(i, page)| (page.url.as_str(), i))
            .collect();
        let limits = &crawl.settings.limits;
        // What another version found may have no rule here, and what this one
        // has learnt since was not looked for.
        let used = &saved.rules;
        let looked = |rule: &&Rule| {
            used.run.contains_key(rule.code) || used.not_run.iter().any(|code| code == rule.code)
        };
        let known = rules_in(&crawl.settings).filter(looked);
        let known: Vec<&Rule> = known.collect();
        let mut strange: Vec<&Issue> = Vec::new();
        for issue in issues {
            let has_code = |code: &str| code == issue.code;
            if !known.iter().any(|rule| has_code(rule.code))
                && !strange.iter().any(|other| has_code(&other.code))
            {
                strange.push(issue);
            }
        }
        let rules: Vec<[Cow<'a, str>; 6]> = known
            .into_iter()
            .map(|rule| {
                let texts = explanation_for(rule, lang, limits);
                [
                    rule.code.into(),
                    rule.severity.as_str().into(),
                    title_for(rule, lang, limits),
                    texts.meaning,
                    texts.why,
                    texts.fix,
                ]
            })
            .chain(strange.into_iter().map(|issue| {
                let [meaning, why, fix] = of_another_version(lang).map(Cow::from);
                let code: Cow<'a, str> = Cow::Borrowed(&issue.code);
                let severity = issue.severity.as_str().into();
                [code.clone(), severity, code, meaning, why, fix]
            }))
            .collect();
        Self {
            v: DATA_VERSION,
            tool: BRAND,
            version: &saved.version,
            seed: &crawl.seed,
            started: &crawl.started,
            command: command(crawl, lang),
            config: crawl.config.as_deref().map(|text| [CONFIG_FILE, text]),
            list_file: (crawl.settings.mode == Mode::List).then_some(LIST_FILE),
            headers_file: (!crawl.settings.headers.is_empty()).then_some(HEADERS_FILE),
            settings: &crawl.settings,
            duration: crawl.duration.as_secs_f64(),
            truncated: crawl.truncated,
            interrupted: crawl.interrupted,
            robots: crawl.robots.as_ref(),
            sitemaps: sitemaps(crawl, lang),
            sitemap_urls: crawl.sitemap_urls,
            summary: Summary::new(crawl, issues),
            limits: Limits {
                title: [&TITLE_MIN, &TITLE_MAX].map(|limit| limits.get(limit)),
                description: [&DESCRIPTION_MIN, &DESCRIPTION_MAX].map(|limit| limits.get(limit)),
                slow_ms: limits.get(&SLOW_MS),
                deep_clicks: limits.get(&DEEP_CLICKS),
            },
            issues: issue_rows(issues, &rules, &index, lang),
            rules,
            not_run: None,
            pages: page_rows(crawl, &index, lang),
        }
    }
}

/// What is said of a problem when its rule is not one of this version.
fn of_another_version(lang: Lang) -> [&'static str; 3] {
    match lang {
        Lang::En => [
            "Another version of Crawlroad found this, and this one does not have its explanation.",
            "It counts like the others.",
            "Open the crawl with the version that made it, or with a later one.",
        ],
        Lang::Es => [
            "Esto lo encontró otra versión de Crawlroad, y esta no tiene su explicación.",
            "Cuenta como los demás.",
            "Abre el rastreo con la versión que lo hizo o con una posterior.",
        ],
    }
}

/// The command that repeats the crawl and writes this same report. The one in
/// `crawl.json` does not name the language: it is data.
pub(super) fn command(crawl: &CrawlResult, lang: Lang) -> String {
    let mut command = crawl.command.clone();
    if lang != Lang::default() {
        command.push_str(" --lang ");
        command.push_str(lang.code());
    }
    command
}

/// The sitemaps, with the reasons of the ones that failed in `lang`.
fn sitemaps(crawl: &CrawlResult, lang: Lang) -> Cow<'_, [SitemapFile]> {
    if lang == Lang::En {
        return Cow::Borrowed(&crawl.sitemaps);
    }
    let mut sitemaps = crawl.sitemaps.clone();
    for file in &mut sitemaps {
        file.error = file
            .error
            .as_deref()
            .map(|error| failure(error, lang).into_owned());
    }
    Cow::Owned(sitemaps)
}

/// The pages that link to one URL.
#[derive(Default)]
struct Inlinks<'a> {
    from: HashSet<usize>,
    first: Vec<Inlink<'a>>,
    /// The first one that is a click closer to the start.
    closer: Option<usize>,
}

fn page_rows<'a>(
    crawl: &'a CrawlResult,
    index: &HashMap<&str, usize>,
    lang: Lang,
) -> Vec<PageRow<'a>> {
    let mut inlinks: Vec<Inlinks> = Vec::new();
    inlinks.resize_with(crawl.pages.len(), Inlinks::default);
    for edge in &crawl.edges {
        let (Some(&from), Some(&to)) = (index.get(edge.from.as_str()), index.get(edge.to.as_str()))
        else {
            continue;
        };
        let links = &mut inlinks[to];
        if from == to || !links.from.insert(from) {
            continue;
        }
        if links.first.len() < INLINKS_MAX {
            links.first.push(Inlink(
                from,
                clip(edge.name()).0,
                (edge.kind == LinkKind::Image).into(),
                edge.nofollow.into(),
            ));
        }
        let (source, target) = (&crawl.pages[from], &crawl.pages[to]);
        if links.closer.is_none()
            && source.internal
            && source.depth.is_some()
            && source.depth.map(|depth| depth + 1) == target.depth
        {
            links.closer = Some(from);
        }
    }

    let alternates: Vec<Vec<Alternate>> = crawl
        .pages
        .iter()
        .map(|page| alternates(page, index))
        .collect();
    let mut named_by: Vec<Vec<usize>> = vec![Vec::new(); crawl.pages.len()];
    for (from, alternates) in alternates.iter().enumerate() {
        for Alternate(_, target, _) in alternates {
            // One page can give several codes to the same URL.
            if let Target::Page(to) = *target
                && to != from
                && named_by[to].last() != Some(&from)
            {
                named_by[to].push(from);
            }
        }
    }

    // A redirect costs no click: it is at the same depth as its target. The same
    // goes for a meta refresh, unless it waits.
    let mut redirected: HashMap<(&str, Option<u32>), usize> = HashMap::new();
    for (i, page) in crawl.pages.iter().enumerate() {
        if let Some(target) = &page.redirect_to {
            redirected.entry((target, page.depth)).or_insert(i);
        }
        let refresh = page
            .html
            .as_ref()
            .and_then(|html| html.meta_refresh.as_ref());
        if let Some(refresh) = refresh.filter(|refresh| refresh.url != page.url) {
            let clicks = u32::from(refresh.seconds > 0);
            let depth = page.depth.map(|depth| depth + clicks);
            redirected.entry((&refresh.url, depth)).or_insert(i);
        }
    }

    crawl
        .pages
        .iter()
        .zip(inlinks)
        .zip(alternates.into_iter().zip(named_by))
        .map(|((page, links), (mut alternates, mut named_by))| {
            let (versions, names) = (alternates.len(), named_by.len());
            alternates.truncate(HREFLANG_MAX);
            named_by.truncate(NAMED_BY_MAX);
            let (indexable, why) = page.indexability();
            let via = match page.depth {
                None | Some(0) => None,
                Some(_) => links
                    .closer
                    .or_else(|| redirected.get(&(page.url.as_str(), page.depth)).copied()),
            };
            PageRow {
                u: &page.url,
                x: !page.internal,
                s: page.status,
                e: page.error.as_deref().map(|error| failure(error, lang)),
                ct: page
                    .content_type
                    .as_deref()
                    .map(|value| clip(value.split(';').next().unwrap_or_default().trim()).0),
                r: page.redirect_to.as_deref().map(|url| target(url, index)),
                d: page.depth,
                ms: page.response_ms,
                b: page.size_bytes,
                z: clipped(&page.content_encoding),
                zb: page.transferred_bytes,
                cc: clipped(&page.cache_control),
                ch: page
                    .canonical_header
                    .iter()
                    .take(H1_MAX)
                    .map(|url| canonical(page, url))
                    .collect(),
                lo: page.loaded.as_ref().map(|loaded| LoadedRow {
                    kind: loaded.kind,
                    n: loaded.pages,
                    eg: target(&loaded.example, index),
                    css: loaded.stylesheet.as_deref().map(|url| target(url, index)),
                }),
                rb: page.blocked_by_robots,
                sm: page.in_sitemap,
                xr: clipped(&page.x_robots_tag),
                ix: page.internal && indexable,
                why: if page.internal { why } else { "" },
                n: links.from.len(),
                ls: page.link_score,
                inlinks: links.first,
                via,
                hl: alternates,
                hln: (versions > HREFLANG_MAX).then_some(versions),
                hb: named_by,
                hbn: (names > NAMED_BY_MAX).then_some(names),
                xt: extracted(page),
                h: page.html.as_ref().map(|html| html_row(page, html, index)),
            }
        })
        .collect()
}

/// The values of each field, cut like any other text of a page.
fn extracted(page: &Page) -> Vec<Option<Values<'_>>> {
    let fields = page.extracted.0.iter();
    fields
        .map(|(_, values)| {
            let values = values.as_ref()?;
            let first = values.iter().take(EXTRACTED_MAX);
            let first = first.map(|value| clip(value).0).collect();
            Some(Values(first, values.len()))
        })
        .collect()
}

/// What the hreflang of `page` says, each version once.
fn alternates<'a>(page: &'a Page, index: &HashMap<&str, usize>) -> Vec<Alternate<'a>> {
    let mut found: Vec<Alternate> = Vec::new();
    let mut place: HashMap<(&str, &str), usize> = HashMap::new();
    for (source, entry) in page.hreflang() {
        let source = match source {
            HreflangSource::Html => 1,
            HreflangSource::Header => 2,
            HreflangSource::Sitemap => 4,
        };
        let at = *place.entry((&entry.lang, &entry.href)).or_insert_with(|| {
            found.push(Alternate(
                clip(&entry.lang).0,
                target(&entry.href, index),
                0,
            ));
            found.len() - 1
        });
        found[at].2 |= source;
    }
    found
}

fn target<'a>(url: &'a str, index: &HashMap<&str, usize>) -> Target<'a> {
    match index.get(url) {
        Some(&page) => Target::Page(page),
        None => Target::Url(url),
    }
}

fn canonical<'a>(page: &Page, url: &'a str) -> CanonicalRef<'a> {
    if url == page.url {
        CanonicalRef::Itself(1)
    } else {
        CanonicalRef::Url(url)
    }
}

fn html_row<'a>(page: &'a Page, html: &'a HtmlData, index: &HashMap<&str, usize>) -> HtmlRow<'a> {
    let several = |count: usize| (count > 1).then_some(count);
    let (title, title_length) = html.title.as_deref().map(clip).unzip();
    let (description, description_length) = html.description.as_deref().map(clip).unzip();
    HtmlRow {
        t: title,
        tl: title_length.flatten(),
        tn: several(html.title_count),
        ds: description,
        dl: description_length.flatten(),
        dn: several(html.description_count),
        mr: clipped(&html.meta_robots),
        c: html.canonical.as_deref().map(|url| canonical(page, url)),
        cn: several(html.canonical_count),
        h1: html
            .h1
            .iter()
            .take(H1_MAX)
            .map(|text| clip(text).0)
            .collect(),
        hn: (html.h1.len() > H1_MAX).then_some(html.h1.len()),
        h2: html.h2_count,
        lang: clipped(&html.lang),
        rf: html
            .meta_refresh
            .as_ref()
            .map(|refresh| (refresh.seconds, target(&refresh.url, index))),
        vp: (!html.has_viewport).then_some(0),
        w: html.word_count,
        img: html.image_count,
        alt: html.images_missing_alt,
        ld: html.json_ld_count,
        lx: html.json_ld_invalid.len(),
        lu: html.json_ld_unchecked,
        lt: &html.json_ld_types,
        og: html.has_open_graph,
        mx: html.mixed_content,
        li: html.internal_links,
        le: html.external_links,
    }
}

fn issue_rows<'a>(
    issues: &'a [Issue],
    rules: &[[Cow<str>; 6]],
    index: &HashMap<&str, usize>,
    lang: Lang,
) -> Vec<IssueRow<'a>> {
    let rules = rules.iter().enumerate();
    let rules: HashMap<&str, usize> = rules.map(|(i, rule)| (&*rule[0], i)).collect();
    issues
        .iter()
        .map(|issue| {
            let rule = rules[&*issue.code];
            let detail = pieces(&issue.data, index, lang);
            match index.get(issue.url.as_str()) {
                Some(&page) => IssueRow::OnPage(rule, page, detail),
                None => IssueRow::Elsewhere(rule, -1, detail, &issue.url),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::page::tests::{keys, no_piece_ends_its_element};
    use super::*;

    #[test]
    fn the_pieces_fit_together() {
        for &lang in Lang::ALL {
            no_piece_ends_its_element(PAGE, &[CSS], &[SCRIPT, words(lang)]);
        }
    }

    /// The name of the program comes from `BRAND` and `NAME`, and only from
    /// there.
    #[test]
    fn the_name_is_not_written_in_the_assets() {
        for &lang in Lang::ALL {
            for piece in [PAGE, CSS, SCRIPT, words(lang)] {
                assert!(!piece.to_lowercase().contains(crate::NAME));
            }
        }
    }

    /// A word that is missing in one language would be an `undefined` in the
    /// report.
    #[test]
    fn every_language_has_the_same_words() {
        let english = keys(words(Lang::En));
        // The scanner sees the keys of every depth.
        for key in [
            "lang",
            "num",
            "pageHtml.skip",
            "severity.error.title",
            "reasons.404",
            "why.request failed",
            "lenses.response.groups.ok.label",
            "columns.inl.desc",
            "about.notes",
            "sheet.withTextHtml",
            "cannotCopy",
        ] {
            assert!(english.contains(key), "{key} was not found: {english:?}");
        }
        for &lang in Lang::ALL {
            let these = keys(words(lang));
            let missing: Vec<_> = english.difference(&these).collect();
            let extra: Vec<_> = these.difference(&english).collect();
            assert!(missing.is_empty(), "{lang:?} does not have {missing:?}");
            assert!(extra.is_empty(), "only {lang:?} has {extra:?}");
            // It says which language it is.
            assert!(words(lang).contains(&format!("\n    lang: '{}',", lang.code())));
        }
    }

    /// Every word the page asks for is in every language.
    #[test]
    fn the_words_of_the_page_are_in_every_language() {
        for &lang in Lang::ALL {
            let words = words(lang);
            for attribute in ["data-t", "data-t-label", "data-t-hint"] {
                for piece in PAGE.split(&format!(" {attribute}=\"")).skip(1) {
                    let key = piece.split('"').next().unwrap();
                    assert!(
                        words.contains(&format!("\n      {key}: '")),
                        "{lang:?}: {key}"
                    );
                }
            }
        }
    }
}
