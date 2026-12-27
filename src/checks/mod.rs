//! Turns the record of a crawl into a list of issues.
//!
//! The rules are in families, one file each, with everything that is theirs:
//! the rules, their limits, their logic, how they say what they found and
//! their tests. `docs/ADDING-RULES.md` explains how to add one.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use serde::Serialize;

use crate::config::Settings;
use crate::detail::{Detail, LinkedFrom};
use crate::explanations::Texts;
use crate::limits::{Limit, Limits};
use crate::model::{CrawlResult, Edge, HtmlData, Page};
use crate::urls::split_page_number;

pub(crate) mod addresses;
pub(crate) mod content;
pub(crate) mod hreflang;
pub(crate) mod indexing;
pub(crate) mod links;
pub(crate) mod metadata;
pub(crate) mod redirects;
pub(crate) mod resources;
pub(crate) mod responses;
pub(crate) mod sitemaps;
pub(crate) mod structured_data;

/// Within a severity, the rules of a family go after those of the ones above
/// it (see [`RULES`]).
const FAMILIES: &[Family] = &[
    responses::FAMILY,
    redirects::FAMILY,
    addresses::FAMILY,
    metadata::FAMILY,
    content::FAMILY,
    indexing::FAMILY,
    sitemaps::FAMILY,
    links::FAMILY,
    resources::FAMILY,
    hreflang::FAMILY,
    structured_data::FAMILY,
];

/// Rules about the same thing, which live in the same file.
struct Family {
    rules: &'static [Rule],
    /// The limits its rules compare with: the ones people can change.
    limits: &'static [Limit],
    check: fn(&Site, &mut Issues),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Broken for users or search engines. Fix first.
    Error,
    /// Probably hurting; worth a look.
    Warning,
    /// Good to know. Often intentional.
    Notice,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Notice => "notice",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Rule {
    pub code: &'static str,
    pub severity: Severity,
    pub texts: &'static Texts,
}

const fn rule(code: &'static str, severity: Severity, texts: &'static Texts) -> Rule {
    Rule {
        code,
        severity,
        texts,
    }
}

/// Every check Crawlroad knows, in the order they are reported: by severity
/// and, within each one, first the rules of version 0.1 in the order they had
/// there, and then the rest, family by family.
pub static RULES: LazyLock<Vec<Rule>> = LazyLock::new(|| {
    let mut rules: Vec<Rule> = FAMILIES.iter().flat_map(|f| f.rules).copied().collect();
    let place = |code| VERSION_0_1.iter().position(|old| *old == code);
    rules.sort_by_key(|rule| (rule.severity, place(rule.code).unwrap_or(usize::MAX)));
    rules
});

/// The order of the first rules. It can be seen in `issues.csv` and in
/// `crawlroad explain`, so it does not change. New rules do not go here.
const VERSION_0_1: &[&str] = &[
    "broken-page",
    "fetch-error",
    "redirect-loop",
    "missing-title",
    "canonical-broken",
    "noindex-in-sitemap",
    "sitemap-non-200",
    "mixed-content",
    "redirect-chain",
    "internal-redirect-link",
    "broken-external-link",
    "duplicate-title",
    "duplicate-description",
    "duplicate-content",
    "multiple-titles",
    "multiple-descriptions",
    "multiple-canonicals",
    "missing-description",
    "missing-h1",
    "orphan-page",
    "http-page",
    "image-missing-alt",
    "missing-lang",
    "missing-viewport",
    "title-too-long",
    "title-too-short",
    "description-too-long",
    "description-too-short",
    "multiple-h1",
    "missing-canonical",
    "canonicalised",
    "noindex",
    "blocked-by-robots",
    "not-in-sitemap",
    "slow-response",
    "deep-page",
    "no-sitemap",
    "no-robots-txt",
];

pub fn rule_for(code: &str) -> Option<&'static Rule> {
    RULES.iter().find(|rule| rule.code == code)
}

/// The rules that say something false, or nothing, unless the crawl follows the
/// links of the site: they need all of its pages, the images and files that go
/// with them, or the start page, which tells the menus of the site from the text
/// of each page. With `--list` and `--sitemap-only` they do not run.
const NEED_LINKS_FOLLOWED: &[&str] = &[
    "orphan-page",
    "deep-page",
    "few-inlinks",
    "only-nofollow-links",
    "not-in-sitemap",
    "broken-external-link",
    "broken-resource",
    "heavy-image",
    "short-cache",
    "near-duplicate-content",
    "thin-content",
    "no-404-status",
];

/// The rules that run in a crawl with these settings.
pub fn rules_in(settings: &Settings) -> impl Iterator<Item = &'static Rule> {
    RULES.iter().filter(|rule| runs(rule.code, settings))
}

fn runs(code: &str, settings: &Settings) -> bool {
    let known = settings.mode.follows_links() || !NEED_LINKS_FOLLOWED.contains(&code);
    known && !settings.disabled_rules.contains(&code)
}

/// Every limit that can be changed.
pub fn limits() -> impl Iterator<Item = &'static Limit> {
    FAMILIES.iter().flat_map(|family| family.limits)
}

#[derive(Debug, Clone, Serialize)]
pub struct Issue {
    pub severity: Severity,
    pub code: &'static str,
    pub url: String,
    /// What was found, as a phrase in English.
    pub detail: String,
    /// The same, as data.
    pub data: Detail,
}

struct Issues<'a> {
    found: Vec<Issue>,
    /// They say which rules run.
    settings: &'a Settings,
}

impl Issues<'_> {
    fn is_on(&self, code: &str) -> bool {
        runs(code, self.settings)
    }

    fn add(&mut self, code: &'static str, url: &str, data: Detail) {
        let rule = rule_for(code).unwrap_or_else(|| panic!("unknown rule {code}"));
        if !self.is_on(rule.code) {
            return;
        }
        self.found.push(Issue {
            severity: rule.severity,
            code: rule.code,
            url: url.to_string(),
            detail: data.to_string(),
            data,
        });
    }
}

/// The crawl as the rules look at it.
struct Site<'a> {
    crawl: &'a CrawlResult,
    limits: &'a Limits,
    by_url: HashMap<&'a str, &'a Page>,
    inlinks: HashMap<&'a str, Vec<&'a Edge>>,
    /// The URLs that some other URL redirects to.
    redirect_targets: HashSet<&'a str>,
    /// The URLs that are another address of a page, by their own.
    copies: HashMap<&'a str, addresses::Copy<'a>>,
}

impl<'a> Site<'a> {
    fn new(crawl: &'a CrawlResult) -> Self {
        let mut inlinks: HashMap<&str, Vec<&Edge>> = HashMap::new();
        for edge in crawl.edges.iter().filter(|e| e.from != e.to) {
            inlinks.entry(&edge.to).or_default().push(edge);
        }
        let mut site = Self {
            crawl,
            limits: &crawl.settings.limits,
            by_url: crawl.pages.iter().map(|p| (p.url.as_str(), p)).collect(),
            inlinks,
            redirect_targets: crawl
                .pages
                .iter()
                .filter(|p| p.is_redirect())
                .filter_map(|p| p.redirect_to.as_deref())
                .collect(),
            copies: HashMap::new(),
        };
        site.copies = addresses::copies(&site);
        site
    }

    /// The pages of this site that answered 200 and were read to the end, except
    /// the ones that send everybody to another before they can read them.
    fn html_pages(&self) -> impl Iterator<Item = (&'a Page, &'a HtmlData)> {
        self.crawl
            .pages
            .iter()
            .filter(|page| page.internal && page.status == Some(200) && page.error.is_none())
            .filter(|page| !page.is_passed_over())
            .filter_map(|page| Some((page, page.html.as_ref()?)))
    }

    /// The ones of those that a search engine could index.
    fn indexable_pages(&self) -> impl Iterator<Item = (&'a Page, &'a HtmlData)> {
        self.html_pages().filter(|(page, _)| page.indexability().0)
    }

    /// The links to `url`, except its own.
    fn inlinks(&self, url: &str) -> &[&'a Edge] {
        self.inlinks.get(url).map_or(&[], Vec::as_slice)
    }

    /// The pages that link to `url`; `None` when there are none.
    fn linked_from(&self, url: &str) -> Option<LinkedFrom> {
        linked_from(self.inlinks(url))
    }
}

/// The pages behind `sources`; `None` when nothing links to the URL.
fn linked_from(sources: &[&Edge]) -> Option<LinkedFrom> {
    let distinct: HashSet<&str> = sources.iter().map(|e| e.from.as_str()).collect();
    sources.first().map(|first| LinkedFrom {
        pages: distinct.len(),
        example: first.from.clone(),
    })
}

/// Flag every group of two or more indexable pages sharing `key`. With
/// `lists_share`, the pages of one list can share it: `/blog`, `/blog?page=2`…
/// Another address of a page is not another page: `addresses` tells about those.
fn duplicates(
    site: &Site,
    issues: &mut Issues,
    code: &'static str,
    lists_share: bool,
    key: impl Fn(&Page, &HtmlData) -> Option<String>,
) {
    let mut groups: HashMap<String, Vec<&Page>> = HashMap::new();
    let is_copy = |page: &Page| site.copies.contains_key(page.url.as_str());
    for (page, html) in site.indexable_pages().filter(|(page, _)| !is_copy(page)) {
        if let Some(key) = key(page, html) {
            groups.entry(key).or_default().push(page);
        }
    }
    for group in groups.values().filter(|g| g.len() > 1) {
        let lists: Vec<(String, bool)> = group
            .iter()
            .map(|page| {
                let (list, number) = split_page_number(&page.url);
                (list, number.is_some())
            })
            .collect();
        // How many pages there are of each list, and how many with a number.
        let mut sizes: HashMap<&str, (usize, usize)> = HashMap::new();
        for (list, numbered) in &lists {
            let (all, with_number) = sizes.entry(list).or_default();
            *all += 1;
            *with_number += usize::from(*numbered);
        }
        for (page, (list, numbered)) in group.iter().zip(&lists) {
            // Two addresses without a number are not two pages of a list.
            let allowed =
                |other: &(String, bool)| lists_share && (*numbered || other.1) && other.0 == *list;
            let (all, with_number) = sizes[list.as_str()];
            let other_pages = group.len()
                - match (lists_share, numbered) {
                    (false, _) => 1,
                    (true, true) => all,
                    (true, false) => with_number + 1,
                };
            if other_pages == 0 {
                continue;
            }
            let other = group
                .iter()
                .zip(&lists)
                .find(|(other, list)| other.url != page.url && !allowed(list));
            let example = other.map(|(other, _)| other.url.clone());
            issues.add(
                code,
                &page.url,
                Detail::Shared {
                    other_pages,
                    example: example.unwrap_or_default(),
                },
            );
        }
    }
}

/// Judge `crawl` with the rules and the limits of its settings.
pub fn analyze(crawl: &CrawlResult) -> Vec<Issue> {
    let site = Site::new(crawl);
    let mut issues = Issues {
        found: Vec::new(),
        settings: &crawl.settings,
    };
    for family in FAMILIES {
        (family.check)(&site, &mut issues);
    }

    // Stable, readable order: by rule, then by URL.
    let mut found = issues.found;
    let order: HashMap<&str, usize> = RULES.iter().enumerate().map(|(i, r)| (r.code, i)).collect();
    found.sort_by(|a, b| (order[a.code], &a.url).cmp(&(order[b.code], &b.url)));
    found
}

/// What the tests of every family use.
#[cfg(test)]
pub(crate) mod testing {
    use std::time::Duration;

    use serde_json::Value;
    use url::Url;

    use super::*;
    use crate::config::Config;
    use crate::explanations::Lang;
    use crate::main_text::{MainText, mix};
    use crate::model::{LinkKind, SitemapFile};

    /// Check how findings are said: in English and in JSON, which are both a
    /// public format, and in Spanish.
    pub fn assert_said(findings: &[(Detail, &str, &str, Value)]) {
        for (detail, english, spanish, json) in findings {
            assert_eq!(detail.to_string(), *english);
            assert_eq!(detail.phrase(Lang::Es), *spanish);
            assert_eq!(serde_json::to_value(detail).unwrap(), *json, "{english}");
        }
    }

    pub fn path() -> Vec<String> {
        vec!["https://a.com/1".into(), "https://a.com/2".into()]
    }

    /// A page with nothing to report.
    pub fn good(url: &str) -> Page {
        Page {
            url: url.into(),
            internal: true,
            depth: Some(1),
            status: Some(200),
            content_type: Some("text/html".into()),
            response_ms: Some(120),
            in_sitemap: true,
            html: Some(HtmlData {
                title: Some(format!("A perfectly reasonable title for {url}")),
                title_count: 1,
                description: Some(format!(
                    "A description that is long enough to pass the minimum length check, written for {url}."
                )),
                description_count: 1,
                canonical: Some(url.into()),
                canonical_count: 1,
                h1: vec!["Heading".into()],
                lang: Some("en".into()),
                has_viewport: true,
                word_count: 300,
                content_hash: url.into(),
                main_text: MainText::of(&[&words(url, 300)]),
                ..HtmlData::default()
            }),
            ..Page::default()
        }
    }

    /// A text of `n` words that is different for each `about`.
    pub fn words(about: &str, n: usize) -> String {
        let seed = about.bytes().fold(7, |seed, b| mix(seed ^ u64::from(b)));
        let words = (0..n as u64).map(|i| format!("w{:x}", mix(seed ^ (i << 32))));
        words.collect::<Vec<_>>().join(" ")
    }

    pub fn status(url: &str, status: u16) -> Page {
        Page {
            url: url.into(),
            internal: true,
            depth: Some(1),
            status: Some(status),
            ..Page::default()
        }
    }

    pub fn redirect(url: &str, to: &str) -> Page {
        Page {
            redirect_to: Some(to.into()),
            ..status(url, 301)
        }
    }

    pub fn link(from: &str, to: &str) -> Edge {
        Edge {
            from: from.into(),
            to: to.into(),
            kind: LinkKind::Anchor,
            text: "x".into(),
            nofollow: false,
            internal: true,
            other_texts: Vec::new(),
            also_followed: false,
        }
    }

    /// A crawl of `https://a.com/`, a server with nothing to report.
    pub fn crawl(pages: Vec<Page>, edges: Vec<Edge>) -> CrawlResult {
        let seed = Url::parse("https://a.com/").unwrap();
        let settings = Settings::new(&Config::new(seed.clone()));
        CrawlResult {
            started: "2026-12-23T12:00:16+01:00".into(),
            command: settings.command(&seed),
            config: settings.config_file_text(),
            settings,
            seed: seed.into(),
            pages,
            edges,
            robots: None,
            sitemaps: vec![SitemapFile {
                url: "https://a.com/sitemap.xml".into(),
                status: Some(200),
                is_index: false,
                entries: 1,
                error: None,
            }],
            sitemap_urls: 1,
            missing_page: None,
            hsts: [("a.com".into(), "max-age=31536000".into())].into(),
            duration: Duration::ZERO,
            truncated: false,
            interrupted: false,
        }
    }

    pub fn codes(issues: &[Issue], url: &str) -> Vec<&'static str> {
        issues
            .iter()
            .filter(|i| i.url == url)
            .map(|i| i.code)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::testing::*;
    use super::*;

    #[test]
    fn rule_codes_are_unique() {
        let mut seen = HashSet::new();
        for rule in RULES.iter() {
            assert!(seen.insert(rule.code), "duplicate rule {}", rule.code);
        }
    }

    #[test]
    fn the_rules_that_need_links_exist() {
        for code in NEED_LINKS_FOLLOWED {
            assert!(rule_for(code).is_some(), "{code}");
        }
    }

    #[test]
    fn rules_keep_their_order() {
        let codes: Vec<_> = RULES.iter().map(|rule| rule.code).collect();
        let old: Vec<_> = codes
            .iter()
            .copied()
            .filter(|code| VERSION_0_1.contains(code))
            .collect();
        assert_eq!(old, VERSION_0_1);
        assert!(RULES.is_sorted_by_key(|rule| rule.severity));
    }

    #[test]
    fn limits_have_their_own_name_and_make_sense() {
        let mut seen = HashMap::new();
        for limit in limits() {
            let repeated = seen.insert(limit.name, limit.default);
            assert!(repeated.is_none(), "duplicate limit {}", limit.name);
        }
        for (name, min) in &seen {
            if let Some(what) = name.strip_suffix("_min")
                && let Some(max) = seen.get(format!("{what}_max").as_str())
            {
                assert!(min <= max, "{name}");
            }
        }
    }

    #[test]
    fn rules_that_are_off_find_nothing() {
        let mut page = good("https://a.com/");
        page.html.as_mut().unwrap().h1.clear();
        page.html.as_mut().unwrap().lang = None;
        let mut crawl = crawl(vec![page], vec![]);
        assert_eq!(
            codes(&analyze(&crawl), "https://a.com/"),
            vec!["missing-h1", "missing-lang"]
        );
        crawl.settings.disabled_rules = vec!["missing-h1"];
        assert_eq!(
            codes(&analyze(&crawl), "https://a.com/"),
            vec!["missing-lang"]
        );
    }

    #[test]
    fn a_healthy_page_raises_nothing() {
        let issues = analyze(&crawl(vec![good("https://a.com/")], vec![]));
        assert!(issues.is_empty(), "{issues:?}");
    }

    #[test]
    fn on_page_problems() {
        let mut page = good("https://a.com/");
        {
            let html = page.html.as_mut().unwrap();
            html.title = None;
            html.title_count = 0;
            html.description = Some("Too short.".into());
            html.h1.clear();
            html.canonical = None;
            html.lang = None;
            html.has_viewport = false;
            html.image_count = 4;
            html.images_missing_alt = 3;
            html.mixed_content = 1;
        }
        page.response_ms = Some(3500);
        page.depth = Some(6);
        let issues = analyze(&crawl(vec![page], vec![]));
        let mut found = codes(&issues, "https://a.com/");
        found.sort_unstable();
        assert_eq!(
            found,
            vec![
                "deep-page",
                "description-too-short",
                "image-missing-alt",
                "missing-canonical",
                "missing-h1",
                "missing-lang",
                "missing-title",
                "missing-viewport",
                "mixed-content",
                "slow-response",
            ]
        );
    }
}
