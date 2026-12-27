//! What search engines are told to index: canonicals, noindex, robots.txt.

use serde::{Deserialize, Serialize};

use super::links::{PAGINATED_CANONICAL, canonical_to_first_page};
use super::{Family, Issues, Need, ONLY_THE_PAGE, Severity, Site, rule};
use crate::detail::{Answer, Detail, Part, Tag, joined};
use crate::explanations::{Lang, indexing as texts};
use crate::model::Page;
use crate::saved::present;

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule(
            "canonical-broken",
            Severity::Error,
            &texts::CANONICAL_BROKEN,
            ONLY_THE_PAGE,
        ),
        rule(
            "multiple-canonicals",
            Severity::Warning,
            &texts::MULTIPLE_CANONICALS,
            ONLY_THE_PAGE,
        ),
        rule(
            "missing-canonical",
            Severity::Notice,
            &texts::MISSING_CANONICAL,
            ONLY_THE_PAGE,
        ),
        rule(
            "canonicalised",
            Severity::Notice,
            &texts::CANONICALISED,
            &[Need::Rule(PAGINATED_CANONICAL)],
        ),
        rule("noindex", Severity::Notice, &texts::NOINDEX, ONLY_THE_PAGE),
        rule(
            "blocked-by-robots",
            Severity::Notice,
            &texts::BLOCKED_BY_ROBOTS,
            &[Need::WholeSite],
        ),
        rule(
            "no-robots-txt",
            Severity::Notice,
            &texts::NO_ROBOTS_TXT,
            ONLY_THE_PAGE,
        ),
    ],
    limits: &[],
    check,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Finding {
    // Before the next one, which has only a part of its fields: that is how
    // they are told apart when they are read back.
    BrokenCanonical {
        canonical: String,
        canonical_answer: Answer,
    },
    Canonical {
        canonical: String,
    },
    /// The HTML and the `Link` header do not agree, or the header has several.
    CanonicalsInHeader {
        #[serde(deserialize_with = "present")]
        canonical_html: Option<String>,
        canonical_header: Vec<String>,
    },
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        let (canonical, answer) = match self {
            Finding::CanonicalsInHeader {
                canonical_html,
                canonical_header,
            } => {
                let (html, header) = match lang {
                    Lang::En => ("HTML: ", "HTTP header: "),
                    Lang::Es => ("HTML: ", "cabecera HTTP: "),
                };
                let mut parts = Vec::new();
                if let Some(canonical) = canonical_html {
                    parts.push(Part::Text(html.into()));
                    parts.push(Part::Url(canonical));
                    parts.push(Part::Text("; ".into()));
                }
                parts.push(Part::Text(header.into()));
                parts.extend(joined(canonical_header, ", "));
                return parts;
            }
            Finding::Canonical { canonical } => (canonical, None),
            Finding::BrokenCanonical {
                canonical,
                canonical_answer,
            } => (canonical, Some(canonical_answer)),
        };
        let before = match (lang, answer) {
            (Lang::En, None) => "canonical is ",
            (Lang::En, Some(_)) => "canonical ",
            (Lang::Es, _) => "su canonical es ",
        };
        let mut parts = vec![Part::Text(before.into()), Part::Url(canonical)];
        if let Some(answer) = answer {
            let said = answer.say(lang);
            parts.push(Part::Text(match lang {
                Lang::En => format!(" answers {said}"),
                Lang::Es if answer.blocked_by_robots => format!(", {said}"),
                Lang::Es => format!(", que {said}"),
            }));
        }
        parts
    }
}

fn check(site: &Site, issues: &mut Issues) {
    for page in site.crawl.pages.iter().filter(|p| p.blocked_by_robots) {
        if let Some(linked_from) = site.linked_from(&page.url) {
            let linked = Detail::Linked { linked_from };
            issues.add("blocked-by-robots", &page.url, linked);
        }
    }

    for (page, _) in site.html_pages() {
        let url = page.url.as_str();
        check_canonical(site, page, issues);
        if page.canonical().is_none() {
            issues.add("missing-canonical", url, Detail::None);
        }
        if page.noindex() {
            issues.add("noindex", url, Detail::None);
        }
    }
    // A PDF can also be in search results, and say its canonical in the header.
    // The images and the files of a page are not there for that.
    for page in site.crawl.pages.iter().filter(|page| {
        let read = page.internal && page.status == Some(200) && page.html.is_none();
        read && page.loaded.is_none() && !page.is_type("image/")
    }) {
        check_canonical(site, page, issues);
    }

    if let Some(robots) = &site.crawl.robots
        && matches!(robots.status, Some(400..=499))
    {
        let missing = Detail::Answer {
            answer: Answer {
                status: robots.status,
                error: None,
                blocked_by_robots: false,
            },
            redirect_to: None,
            linked_from: None,
        };
        issues.add("no-robots-txt", &robots.url, missing);
    }
}

/// Check the canonical of `page`, if it has any.
fn check_canonical(site: &Site, page: &Page, issues: &mut Issues) {
    let url = page.url.as_str();
    let html = page.html.as_ref();
    if let Some(canonical) = page.canonical().filter(|canonical| *canonical != url) {
        // Said once, by the rule that knows more about it.
        let of_a_list = html.and_then(|html| canonical_to_first_page(site, page, html));
        if of_a_list.is_none() || !issues.is_on(PAGINATED_CANONICAL) {
            let elsewhere = Finding::Canonical {
                canonical: canonical.into(),
            };
            issues.add("canonicalised", url, Detail::Indexing(elsewhere));
        }
        if let Some(target) = site.by_url.get(canonical)
            && target.status != Some(200)
        {
            let broken = Finding::BrokenCanonical {
                canonical: canonical.into(),
                canonical_answer: Answer::of(target),
            };
            issues.add("canonical-broken", url, Detail::Indexing(broken));
        }
    }

    let tags = html.map_or(0, |html| html.canonical_count);
    // The same one in both places is a normal way of doing it.
    let differ = |other: &String| Some(other.as_str()) != page.canonical();
    if tags > 1 {
        let tag = Tag::Canonical;
        let repeated = Detail::Repeated { tag, count: tags };
        issues.add("multiple-canonicals", url, repeated);
    } else if page.canonical_header.iter().any(differ) {
        let several = Finding::CanonicalsInHeader {
            canonical_html: html.and_then(|html| html.canonical.clone()),
            canonical_header: page.canonical_header.clone(),
        };
        issues.add("multiple-canonicals", url, Detail::Indexing(several));
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::analyze;
    use crate::checks::testing::*;

    #[test]
    fn findings() {
        let broken = |status, error: Option<&str>, blocked_by_robots| {
            Detail::Indexing(Finding::BrokenCanonical {
                canonical: "https://a.com/x".into(),
                canonical_answer: Answer {
                    status,
                    error: error.map(String::from),
                    blocked_by_robots,
                },
            })
        };
        let json = |status: Option<u16>, error: Option<&str>, blocked: bool| {
            json!({
                "canonical": "https://a.com/x",
                "canonical_answer": {
                    "status": status, "error": error, "blocked_by_robots": blocked
                }
            })
        };
        assert_said(&[
            (
                Detail::Indexing(Finding::Canonical {
                    canonical: "https://a.com/".into(),
                }),
                "canonical is https://a.com/",
                "su canonical es https://a.com/",
                json!({"canonical": "https://a.com/"}),
            ),
            (
                broken(Some(404), None, false),
                "canonical https://a.com/x answers 404",
                "su canonical es https://a.com/x, que responde 404",
                json(Some(404), None, false),
            ),
            (
                broken(None, Some("timed out"), false),
                "canonical https://a.com/x answers timed out",
                "su canonical es https://a.com/x, que no responde: se agotó el tiempo de espera",
                json(None, Some("timed out"), false),
            ),
            (
                broken(None, None, true),
                "canonical https://a.com/x answers blocked by robots.txt",
                "su canonical es https://a.com/x, bloqueada por robots.txt",
                json(None, None, true),
            ),
            (
                broken(None, None, false),
                "canonical https://a.com/x answers not fetched",
                "su canonical es https://a.com/x, que no se ha pedido",
                json(None, None, false),
            ),
            (
                Detail::Indexing(Finding::CanonicalsInHeader {
                    canonical_html: Some("https://a.com/x".into()),
                    canonical_header: path(),
                }),
                "HTML: https://a.com/x; HTTP header: https://a.com/1, https://a.com/2",
                "HTML: https://a.com/x; cabecera HTTP: https://a.com/1, https://a.com/2",
                json!({"canonical_html": "https://a.com/x", "canonical_header": path()}),
            ),
        ]);
    }

    #[test]
    fn a_canonical_in_the_header() {
        let (url, other) = ("https://a.com/p", "https://a.com/other");
        let with = |html: Option<&str>, header: &[&str]| {
            let mut page = good(url);
            let data = page.html.as_mut().unwrap();
            data.canonical = html.map(String::from);
            data.canonical_count = html.iter().len();
            page.canonical_header = header.iter().map(ToString::to_string).collect();
            page
        };
        let found = |page: Page| {
            let gone = status(other, 404);
            let mut found = codes(&analyze(&crawl(vec![page, gone], vec![])), url);
            found.sort_unstable();
            found
        };
        assert_eq!(found(with(None, &[])), ["missing-canonical"]);
        assert!(found(with(None, &[url])).is_empty());
        assert!(found(with(Some(url), &[url])).is_empty());
        assert_eq!(
            found(with(None, &[other])),
            ["canonical-broken", "canonicalised"]
        );
        assert_eq!(found(with(Some(url), &[other])), ["multiple-canonicals"]);
        assert_eq!(found(with(None, &[url, other])), ["multiple-canonicals"]);

        // The first page of a list, from the header too.
        let mut second = with(None, &["https://a.com/p"]);
        second.url = "https://a.com/p?page=2".into();
        let issues = analyze(&crawl(vec![second], vec![]));
        assert_eq!(
            codes(&issues, "https://a.com/p?page=2"),
            ["paginated-canonical"]
        );

        // A PDF, but not an image.
        for (content_type, expected) in [
            (
                "application/pdf",
                &["canonical-broken", "canonicalised"][..],
            ),
            ("image/png", &[]),
        ] {
            let mut file = with(None, &[other]);
            file.html = None;
            file.content_type = Some(content_type.into());
            assert_eq!(found(file), expected);
        }
    }

    #[test]
    fn a_canonical_to_a_missing_page() {
        let mut page = good("https://a.com/dup");
        page.html.as_mut().unwrap().canonical = Some("https://a.com/gone".into());
        let gone = status("https://a.com/gone", 410);
        let issues = analyze(&crawl(vec![page, gone], vec![]));
        assert_eq!(
            codes(&issues, "https://a.com/dup"),
            vec!["canonical-broken", "canonicalised"]
        );
    }

    #[test]
    fn blocked_urls_are_told_when_linked() {
        let blocked = Page {
            url: "https://a.com/private".into(),
            internal: true,
            blocked_by_robots: true,
            depth: Some(1),
            ..Page::default()
        };
        let issues = analyze(&crawl(
            vec![good("https://a.com/"), blocked],
            vec![link("https://a.com/", "https://a.com/private")],
        ));
        assert_eq!(
            codes(&issues, "https://a.com/private"),
            vec!["blocked-by-robots"]
        );
    }
}
