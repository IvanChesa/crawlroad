//! Internal linking: how the pages of the site are reached, and what the links
//! say of them.
//!
//! The rules about links look at the page a link leads to, not at the one it is
//! on: a link that is in the header of every page is one finding, not
//! thousands.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

use super::{Family, Issues, Need, Severity, Site, rule};
use crate::detail::{Detail, LinkedFrom, Part, cantidad, plural};
use crate::explanations::{Lang, links as texts};
use crate::limits::{Limit, Unit};
use crate::link_graph::LinkGraph;
use crate::main_text::plain;
use crate::model::{HtmlData, LinkKind, Page};
use crate::saved::present;
use crate::urls::split_page_number;

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule(
            "orphan-page",
            Severity::Warning,
            &texts::ORPHAN_PAGE,
            &[Need::WholeSite, Need::Sitemaps],
        ),
        rule(
            "deep-page",
            Severity::Notice,
            &texts::DEEP_PAGE,
            &[Need::Limit(DEEP_CLICKS), Need::WholeSite],
        ),
        rule(
            "link-without-text",
            Severity::Warning,
            &texts::LINK_WITHOUT_TEXT,
            &[Need::WholeSite],
        ),
        rule(
            PAGINATED_CANONICAL,
            Severity::Warning,
            &texts::PAGINATED_CANONICAL,
            &[Need::WholeSite],
        ),
        rule(
            "generic-link-text",
            Severity::Notice,
            &texts::GENERIC_LINK_TEXT,
            &[Need::WholeSite],
        ),
        rule(
            "few-inlinks",
            Severity::Notice,
            &texts::FEW_INLINKS,
            &[
                Need::Limit(INLINKS_MIN),
                Need::Limit(INLINKS_SITE_MIN),
                Need::WholeSite,
            ],
        ),
        rule(
            "only-nofollow-links",
            Severity::Notice,
            &texts::ONLY_NOFOLLOW_LINKS,
            &[Need::WholeSite],
        ),
    ],
    limits: &[DEEP_CLICKS, INLINKS_MIN, INLINKS_SITE_MIN],
    check,
};

pub(super) const PAGINATED_CANONICAL: &str = "paginated-canonical";

pub(crate) const DEEP_CLICKS: Limit = Limit::new("deep_clicks", 4, Unit::Clicks);
pub(crate) const INLINKS_MIN: Limit = Limit::new("inlinks_min", 2, Unit::Pages);
/// On a site with fewer indexable pages than this, one link is enough.
pub(crate) const INLINKS_SITE_MIN: Limit = Limit::new("inlinks_site_min", 20, Unit::Pages);

/// Link texts that say nothing of where the link leads, in English and in
/// Spanish. As [`plain`] leaves them: in lower case, without accents nor
/// signs.
#[rustfmt::skip]
const GENERIC: &[&str] = &[
    "article", "check it out", "click", "click here", "click here to read more", "click this link",
    "continue", "continue reading", "details", "discover more", "find out more", "full article",
    "go", "here", "keep reading", "know more", "learn more", "link", "more", "more details",
    "more info", "more information", "page", "press here", "read", "read article", "read full article",
    "read it", "read more", "read more here", "read now", "read on", "read post", "read the article",
    "read the full article", "read this", "see details", "see more", "show more", "tap here",
    "this", "this article", "this link", "this page", "this website", "view", "view article",
    "view details", "view more", "view page", "view post", "visit page", "visit site",
    "visit website", "website",

    "acceder aqui", "aqui", "articulo", "clic", "clic aqui", "click aqui", "conoce mas", "conocer mas",
    "continua leyendo", "continuar", "continuar leyendo", "descubre mas", "descubrir mas", "detalles",
    "enlace", "entra aqui", "este articulo", "este enlace", "esta pagina", "esta web", "haz clic",
    "haz clic aqui", "haz click aqui", "haga clic aqui", "haga click aqui", "ir", "lee mas",
    "leer", "leer articulo", "leer el articulo", "leer entrada", "leer mas", "mas", "mas detalles",
    "mas info", "mas informacion", "mostrar mas", "pagina", "pagina web", "pincha aqui", "pinche aqui",
    "pulsa aqui", "pulse aqui", "saber mas", "seguir leyendo", "sepa mas", "sigue leyendo",
    "sitio web", "ver", "ver aqui", "ver articulo", "ver detalle", "ver detalles", "ver ficha", "ver mas",
    "ver mas detalles", "ver mas informacion", "ver pagina", "visitar pagina", "visitar web", "web",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Finding {
    Deep {
        depth: u32,
    },
    /// The pages whose links here say nothing useful.
    BadText {
        /// The text of those links; the most frequent one, if there are
        /// several. `None` when they have none.
        #[serde(deserialize_with = "present")]
        text: Option<String>,
        linked_from: LinkedFrom,
    },
    /// An orphan, when there are URLs that the crawl was told to leave out: one
    /// of them may have the link that is missing.
    MayBeLinked {
        /// The ones that the pages link to.
        excluded_urls: usize,
        /// One of them.
        example: String,
    },
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        match self {
            Finding::Deep { depth } => {
                let depth = *depth as usize;
                vec![Part::Text(match lang {
                    Lang::En => format!("{} from the start page", plural(depth, "click")),
                    Lang::Es => format!(
                        "a {} de la página de inicio",
                        cantidad(depth, "clic", "clics")
                    ),
                })]
            }
            Finding::BadText { text, linked_from } => {
                let one = linked_from.pages == 1;
                let who = match lang {
                    Lang::En => plural(linked_from.pages, "page"),
                    Lang::Es => cantidad(linked_from.pages, "página", "páginas"),
                };
                let links = match (lang, one) {
                    (Lang::En, true) => "links to it",
                    (Lang::En, false) => "link to it",
                    (Lang::Es, true) => "la enlaza",
                    (Lang::Es, false) => "la enlazan",
                };
                let example = match (lang, one) {
                    (_, true) => ": ",
                    (Lang::En, false) => ", e.g. ",
                    (Lang::Es, false) => ", por ejemplo ",
                };
                let mut parts = match (lang, text) {
                    (Lang::En, None) => {
                        vec![Part::Text(format!("{who} {links} without text{example}"))]
                    }
                    (Lang::Es, None) => {
                        vec![Part::Text(format!("{who} {links} sin texto{example}"))]
                    }
                    (Lang::En, Some(text)) => vec![
                        Part::Text(format!("{who} {links} with the text “")),
                        Part::Quote(text),
                        Part::Text(format!("”{example}")),
                    ],
                    (Lang::Es, Some(text)) => vec![
                        Part::Text(format!("{who} {links} con el texto «")),
                        Part::Quote(text),
                        Part::Text(format!("»{example}")),
                    ],
                };
                parts.push(Part::Url(&linked_from.example));
                parts
            }
            Finding::MayBeLinked {
                excluded_urls,
                example,
            } => {
                let said = match (lang, excluded_urls) {
                    (Lang::En, 1) => "1 excluded URL was not read and may link to it: ".into(),
                    (Lang::En, n) => {
                        format!("{n} excluded URLs were not read and may link to it, e.g. ")
                    }
                    (Lang::Es, 1) => "1 URL excluida no se ha leído y podría enlazarla: ".into(),
                    (Lang::Es, n) => format!(
                        "{} URL excluidas no se han leído y podrían enlazarla, por ejemplo ",
                        lang.number(*n)
                    ),
                };
                vec![Part::Text(said), Part::Url(example)]
            }
        }
    }
}

fn check(site: &Site, issues: &mut Issues) {
    let deep_clicks = site.limits.get(&DEEP_CLICKS);
    let maybe_linked = excluded(site).map_or(Detail::None, Detail::Links);
    for (page, html) in site.html_pages() {
        let url = page.url.as_str();
        match page.depth {
            Some(depth) if u64::from(depth) > deep_clicks => {
                let deep = Finding::Deep { depth };
                issues.add("deep-page", url, Detail::Links(deep));
            }
            None if page.in_sitemap && !site.redirect_targets.contains(url) => {
                issues.add("orphan-page", url, maybe_linked.clone());
            }
            _ => {}
        }
        if let Some(canonical) = canonical_to_first_page(site, page, html) {
            let elsewhere = super::indexing::Finding::Canonical {
                canonical: canonical.to_string(),
            };
            issues.add(PAGINATED_CANONICAL, url, Detail::Indexing(elsewhere));
        }
    }

    let graph = LinkGraph::new(&site.crawl.pages, &site.crawl.edges);
    check_texts(site, &graph, issues);
    check_inlinks(site, &graph, issues);
}

/// The URLs that the pages link to and that `exclude` left out.
fn excluded(site: &Site) -> Option<Finding> {
    if site.crawl.settings.exclude.is_empty() {
        return None;
    }
    // Every other link of a page that was reached by links has been followed.
    let reached = |url: &str| site.by_url.get(url).is_some_and(|p| p.depth.is_some());
    let edges = site.crawl.edges.iter().filter(|edge| {
        edge.internal
            && edge.kind == LinkKind::Anchor
            && !site.by_url.contains_key(edge.to.as_str())
            && reached(&edge.from)
    });
    let urls: BTreeSet<&str> = edges.map(|edge| edge.to.as_str()).collect();
    Some(Finding::MayBeLinked {
        excluded_urls: urls.len(),
        example: urls.first()?.to_string(),
    })
}

/// The canonical of `page` when `page` is the second one of a list, or a later
/// one, and its canonical is the first.
pub(super) fn canonical_to_first_page<'a>(
    site: &Site,
    page: &'a Page,
    html: &HtmlData,
) -> Option<&'a str> {
    let canonical = page.canonical()?;
    let (list, number) = split_page_number(&page.url);
    if number.unwrap_or(1) < 2 {
        return None;
    }
    let (canonical_list, canonical_number) = split_page_number(canonical);
    if canonical_list != list || canonical_number.unwrap_or(1) != 1 {
        return None;
    }
    // If the number changes nothing, it is the same page and that is right.
    let first = site
        .by_url
        .get(canonical)
        .and_then(|first| first.html.as_ref());
    // It may be that, but only the first page can tell.
    if first.is_none() && !site.crawl.settings.mode.follows_links() {
        return None;
    }
    let same = first.is_some_and(|first| first.content_hash == html.content_hash);
    (!same).then_some(canonical)
}

/// Whether the two are pages of the same list.
fn same_list(a: &str, b: &str) -> bool {
    let ((a, page_a), (b, page_b)) = (split_page_number(a), split_page_number(b));
    a == b && page_a.or(page_b).is_some()
}

/// Whether a link with this text could lead anywhere. A lone sign, such as an
/// arrow, says as little as "click here".
fn is_generic(text: &str) -> bool {
    // Any phrase of the list is much shorter.
    if text.len() > 100 {
        return false;
    }
    let words = plain(text);
    words.is_empty() || GENERIC.contains(&words.as_str())
}

/// The links to one page that say nothing useful.
#[derive(Default)]
struct BadTexts<'a> {
    from: BTreeSet<&'a str>,
    /// How many times each text is there.
    texts: BTreeMap<&'a str, usize>,
}

impl BadTexts<'_> {
    fn finding(self) -> Option<Detail> {
        let linked_from = LinkedFrom {
            pages: self.from.len(),
            example: self.from.first()?.to_string(),
        };
        // The first one of the most frequent, in alphabetical order.
        let text = self.texts.iter().rev().max_by_key(|(_, times)| **times);
        Some(Detail::Links(Finding::BadText {
            text: text.map(|(text, _)| text.to_string()),
            linked_from,
        }))
    }
}

fn check_texts(site: &Site, graph: &LinkGraph, issues: &mut Issues) {
    // Most links repeat a few texts.
    let mut generic: HashMap<&str, bool> = HashMap::new();
    let mut bad: HashMap<&str, [BadTexts; 2]> = HashMap::new();
    for edge in &site.crawl.edges {
        if !edge
            .names()
            .all(|name| *generic.entry(name).or_insert_with(|| is_generic(name)))
        {
            continue;
        }
        let Some(target) = graph.target(edge) else {
            continue;
        };
        // An arrow is how the pages of a list link to each other.
        if !edge.name().is_empty() && same_list(&edge.from, target) {
            continue;
        }
        let [without, vague] = bad.entry(target).or_default();
        let name = edge.name();
        if name.is_empty() {
            without.from.insert(&edge.from);
        } else {
            vague.from.insert(&edge.from);
            *vague.texts.entry(name).or_default() += 1;
        }
    }
    for (url, [without, vague]) in bad {
        if let Some(found) = without.finding() {
            issues.add("link-without-text", url, found);
        }
        if let Some(found) = vague.finding() {
            issues.add("generic-link-text", url, found);
        }
    }
}

fn check_inlinks(site: &Site, graph: &LinkGraph, issues: &mut Issues) {
    // The pages that were not visited may have the links that are missing.
    let crawl = site.crawl;
    let settings = &crawl.settings;
    let partial = settings.max_depth.is_some() || !settings.include.is_empty();
    if crawl.truncated || crawl.interrupted || partial {
        return;
    }

    let linked_from = graph.linked_from();
    let mut not_followed: HashMap<&str, BTreeSet<&str>> = HashMap::new();
    for edge in &crawl.edges {
        if let Some(target) = graph.target(edge)
            && !linked_from.contains_key(target)
        {
            not_followed.entry(target).or_default().insert(&edge.from);
        }
    }

    let least = site.limits.get(&INLINKS_MIN);
    let is_large = site.indexable_pages().count() as u64 >= site.limits.get(&INLINKS_SITE_MIN);
    for (page, _) in site.indexable_pages() {
        let url = page.url.as_str();
        if let Some(from) = not_followed.get(url) {
            if page.depth != Some(0) {
                let linked_from = LinkedFrom {
                    pages: from.len(),
                    example: from.first().copied().unwrap_or_default().to_string(),
                };
                issues.add("only-nofollow-links", url, Detail::Linked { linked_from });
            }
        } else if is_large
            // A link from the start page is worth more than several others.
            && page.depth.is_none_or(|depth| depth > 1)
            // The pages of a list only have links from the ones next to them.
            && split_page_number(url).1.unwrap_or(1) < 2
            && let Some(linked_from) = linked_from.get(url)
            && (linked_from.pages as u64) < least
        {
            let linked_from = linked_from.clone();
            issues.add("few-inlinks", url, Detail::Linked { linked_from });
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::testing::*;
    use crate::checks::{Issue, analyze};
    use crate::model::{CrawlResult, Edge};

    #[test]
    fn findings() {
        let bad = |text: Option<&str>, pages| {
            Detail::Links(Finding::BadText {
                text: text.map(String::from),
                linked_from: LinkedFrom {
                    pages,
                    example: "https://a.com/".into(),
                },
            })
        };
        assert_said(&[
            (
                Detail::Links(Finding::Deep { depth: 6 }),
                "6 clicks from the start page",
                "a 6 clics de la página de inicio",
                json!({"depth": 6}),
            ),
            (
                bad(None, 1),
                "1 page links to it without text: https://a.com/",
                "1 página la enlaza sin texto: https://a.com/",
                json!({"text": null, "linked_from": {"pages": 1, "example": "https://a.com/"}}),
            ),
            (
                bad(None, 12),
                "12 pages link to it without text, e.g. https://a.com/",
                "12 páginas la enlazan sin texto, por ejemplo https://a.com/",
                json!({"text": null, "linked_from": {"pages": 12, "example": "https://a.com/"}}),
            ),
            (
                bad(Some("Read more"), 1),
                "1 page links to it with the text “Read more”: https://a.com/",
                "1 página la enlaza con el texto «Read more»: https://a.com/",
                json!({"text": "Read more", "linked_from": {"pages": 1, "example": "https://a.com/"}}),
            ),
            (
                bad(Some("Leer más"), 3),
                "3 pages link to it with the text “Leer más”, e.g. https://a.com/",
                "3 páginas la enlazan con el texto «Leer más», por ejemplo https://a.com/",
                json!({"text": "Leer más", "linked_from": {"pages": 3, "example": "https://a.com/"}}),
            ),
            (
                Detail::Links(Finding::MayBeLinked {
                    excluded_urls: 1,
                    example: "https://a.com/cart".into(),
                }),
                "1 excluded URL was not read and may link to it: https://a.com/cart",
                "1 URL excluida no se ha leído y podría enlazarla: https://a.com/cart",
                json!({"excluded_urls": 1, "example": "https://a.com/cart"}),
            ),
            (
                Detail::Links(Finding::MayBeLinked {
                    excluded_urls: 1200,
                    example: "https://a.com/cart".into(),
                }),
                "1200 excluded URLs were not read and may link to it, e.g. https://a.com/cart",
                "1200 URL excluidas no se han leído y podrían enlazarla, por ejemplo https://a.com/cart",
                json!({"excluded_urls": 1200, "example": "https://a.com/cart"}),
            ),
        ]);
    }

    #[test]
    fn orphans_are_listed_but_not_linked() {
        let mut orphan = good("https://a.com/orphan");
        orphan.depth = None;
        let issues = analyze(&crawl(vec![orphan], vec![]));
        assert_eq!(codes(&issues, "https://a.com/orphan"), vec!["orphan-page"]);
    }

    #[test]
    fn the_list_of_generic_texts_can_match() {
        for text in GENERIC {
            assert_eq!(plain(text), *text);
        }
        for text in [
            "Click here",
            "READ MORE »",
            "Leer más…",
            "¡Haz clic aquí!",
            "→",
            "Más información",
        ] {
            assert!(is_generic(text), "{text}");
        }
        for text in [
            "Shoes",
            "Read more about shoes",
            "2",
            "Mapa web",
            "靴",
            "Next",
        ] {
            assert!(!is_generic(text), "{text}");
        }
    }

    fn named(from: &str, to: &str, text: &str) -> Edge {
        Edge {
            text: text.into(),
            ..link(from, to)
        }
    }

    fn found<'a>(issues: &'a [Issue], code: &str) -> Vec<(&'a str, &'a str)> {
        issues
            .iter()
            .filter(|issue| issue.code == code)
            .map(|issue| (issue.url.as_str(), issue.detail.as_str()))
            .collect()
    }

    #[test]
    fn what_the_links_say() {
        let list = "https://a.com/list";
        let (home, a, b) = ("https://a.com/", "https://a.com/a", "https://a.com/b");
        let pages = vec![
            good(home),
            good(a),
            good(b),
            good(list),
            good("https://a.com/list?page=2"),
            redirect("https://a.com/old", b),
            status("https://a.com/gone", 404),
        ];
        let other = |from, to, text: &str, other: &str| Edge {
            other_texts: vec![other.into()],
            ..named(from, to, text)
        };
        let edges = vec![
            // The logo of every page: one finding.
            named(a, home, ""),
            named(b, home, " "),
            named(home, a, "Read more"),
            named(b, a, "Click here"),
            // Through a redirect.
            named(a, "https://a.com/old", "Read more"),
            // Another link of the same page, or an aria-label, says it.
            other(home, b, "", "The page B"),
            other(a, b, "Read more", "The page B"),
            // The arrows between the pages of a list.
            named(list, "https://a.com/list?page=2", "»"),
            named("https://a.com/list?page=2", list, "«"),
            // To itself, and to something that is not a page.
            named(a, a, ""),
            named(a, "https://a.com/gone", ""),
            named(a, "https://a.com/photo.jpg", ""),
            Edge {
                internal: false,
                ..named(a, "https://other.com/", "")
            },
        ];
        // The parser cleans the texts.
        let edges = edges
            .into_iter()
            .map(|edge| Edge {
                text: edge.text.trim().into(),
                ..edge
            })
            .collect();
        let issues = analyze(&crawl(pages, edges));
        assert_eq!(
            found(&issues, "link-without-text"),
            [(
                home,
                "2 pages link to it without text, e.g. https://a.com/a"
            )]
        );
        assert_eq!(
            found(&issues, "generic-link-text"),
            [
                (
                    a,
                    "2 pages link to it with the text “Click here”, e.g. https://a.com/"
                ),
                (
                    b,
                    "1 page links to it with the text “Read more”: https://a.com/a"
                )
            ]
        );
    }

    /// The start page, a list with links to `n` pages and, on the first of
    /// them, links to all the rest but the last.
    fn blog(n: usize) -> CrawlResult {
        let (home, list) = ("https://a.com/", "https://a.com/blog");
        let post = |i: usize| format!("https://a.com/post-{i:02}");
        let mut pages = vec![good(home), good(list)];
        let mut edges = vec![link(home, list), link(list, home)];
        pages[0].depth = Some(0);
        for i in 0..n {
            let mut page = good(&post(i));
            page.depth = Some(2);
            pages.push(page);
            edges.push(link(list, &post(i)));
            if i > 0 && i < n - 1 {
                edges.push(link(&post(0), &post(i)));
            }
        }
        edges.push(link(&post(1), &post(0)));
        crawl(pages, edges)
    }

    #[test]
    fn pages_with_few_links() {
        let last = "https://a.com/post-29";
        let detail = "linked from 1 page, e.g. https://a.com/blog";
        let few = |crawl: &CrawlResult| found(&analyze(crawl), "few-inlinks").len();

        // The list itself only has one link, but it is on the start page.
        let mut site = blog(30);
        assert_eq!(found(&analyze(&site), "few-inlinks"), [(last, detail)]);
        site.settings.limits.set(&INLINKS_MIN, 3);
        assert_eq!(few(&site), 30);
        site.settings.limits.set(&INLINKS_MIN, 0);
        assert_eq!(few(&site), 0);

        // A small site is left alone, unless they say otherwise.
        let mut small = blog(10);
        assert_eq!(few(&small), 0);
        small.settings.limits.set(&INLINKS_SITE_MIN, 0);
        assert_eq!(few(&small), 1);

        // A crawl that did not see everything cannot tell.
        let mut site = blog(30);
        site.truncated = true;
        assert_eq!(few(&site), 0);
        site.truncated = false;
        site.settings.include = vec!["/post".into()];
        assert_eq!(few(&site), 0);

        // The third page of a list, or one that is not for search engines.
        for change in [
            |page: &mut Page| page.url = "https://a.com/blog?page=3".into(),
            |page: &mut Page| page.x_robots_tag = Some("noindex".into()),
        ] {
            let mut site = blog(30);
            let page = site.pages.last_mut().unwrap();
            change(page);
            page.html.as_mut().unwrap().canonical = Some(page.url.clone());
            let url = page.url.clone();
            for edge in site.edges.iter_mut().filter(|edge| edge.to == last) {
                edge.to = url.clone();
            }
            assert_eq!(few(&site), 0);
        }
    }

    #[test]
    fn links_that_search_engines_are_told_not_to_follow() {
        let (home, login, both) = (
            "https://a.com/",
            "https://a.com/login",
            "https://a.com/both",
        );
        let nofollow = |from, to| Edge {
            nofollow: true,
            ..link(from, to)
        };
        let mut start = good(home);
        start.depth = Some(0);
        let mut edges = vec![
            nofollow(home, login),
            nofollow(both, login),
            nofollow(login, home),
            nofollow(home, both),
            link(login, both),
        ];
        let issues = analyze(&crawl(
            vec![start.clone(), good(login), good(both)],
            edges.clone(),
        ));
        let expected = (login, "linked from 2 pages, e.g. https://a.com/");
        assert_eq!(found(&issues, "only-nofollow-links"), [expected]);

        // It is not said of a page that should not be in search results.
        let mut hidden = good(login);
        hidden.x_robots_tag = Some("noindex".into());
        edges.truncate(1);
        let issues = analyze(&crawl(vec![start, hidden], edges));
        assert!(found(&issues, "only-nofollow-links").is_empty());
    }

    #[test]
    fn later_pages_that_give_way_to_the_first() {
        let page = |url: &str, canonical: &str, content: &str| {
            let mut page = good(url);
            let html = page.html.as_mut().unwrap();
            html.canonical = Some(canonical.into());
            html.content_hash = content.into();
            page
        };
        let list = "https://a.com/blog/";
        let second = "https://a.com/blog/?page=2";
        let pages = vec![
            page(list, list, "1"),
            page(second, list, "2"),
            page("https://a.com/shop/page/3", "https://a.com/shop/", "3"),
            page(
                "https://a.com/news?page=2",
                "https://a.com/news?page=1",
                "4",
            ),
            // Right: itself, a page with everything, the same content.
            page("https://a.com/ok?page=2", "https://a.com/ok?page=2", "5"),
            page(
                "https://a.com/all?page=2",
                "https://a.com/all?view=all",
                "6",
            ),
            page("https://a.com/blog/?page=9", list, "1"),
            // Not a list.
            page("https://a.com/blog/?ref=2", list, "7"),
        ];
        let mut crawl = crawl(pages, vec![]);
        let issues = analyze(&crawl);
        assert_eq!(
            found(&issues, "paginated-canonical"),
            [
                (second, "canonical is https://a.com/blog/"),
                (
                    "https://a.com/news?page=2",
                    "canonical is https://a.com/news?page=1"
                ),
                (
                    "https://a.com/shop/page/3",
                    "canonical is https://a.com/shop/"
                ),
            ]
        );
        // It is said once, by the rule that knows more.
        assert_eq!(codes(&issues, second), ["paginated-canonical"]);
        crawl.settings.disabled_rules = vec!["paginated-canonical".into()];
        assert_eq!(codes(&analyze(&crawl), second), ["canonicalised"]);
    }
}
