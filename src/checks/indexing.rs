//! What search engines are told to index: canonicals, noindex, robots.txt.

use serde::Serialize;

use super::links::{PAGINATED_CANONICAL, canonical_to_first_page};
use super::{Family, Issues, Severity, Site, rule};
use crate::detail::{Answer, Detail, Part, Tag};
use crate::explanations::{Lang, indexing as texts};

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule(
            "canonical-broken",
            Severity::Error,
            &texts::CANONICAL_BROKEN,
        ),
        rule(
            "multiple-canonicals",
            Severity::Warning,
            &texts::MULTIPLE_CANONICALS,
        ),
        rule(
            "missing-canonical",
            Severity::Notice,
            &texts::MISSING_CANONICAL,
        ),
        rule("canonicalised", Severity::Notice, &texts::CANONICALISED),
        rule("noindex", Severity::Notice, &texts::NOINDEX),
        rule(
            "blocked-by-robots",
            Severity::Notice,
            &texts::BLOCKED_BY_ROBOTS,
        ),
        rule("no-robots-txt", Severity::Notice, &texts::NO_ROBOTS_TXT),
    ],
    limits: &[],
    check,
};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Finding {
    Canonical {
        canonical: String,
    },
    BrokenCanonical {
        canonical: String,
        canonical_answer: Answer,
    },
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        let (canonical, answer) = match self {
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

    for (page, html) in site.html_pages() {
        let url = page.url.as_str();
        match &html.canonical {
            None => issues.add("missing-canonical", url, Detail::None),
            Some(canonical) if canonical != url => {
                let elsewhere = Finding::Canonical {
                    canonical: canonical.clone(),
                };
                // Said once, by the rule that knows more about it.
                if !issues.is_on(PAGINATED_CANONICAL)
                    || canonical_to_first_page(site, page, html).is_none()
                {
                    issues.add("canonicalised", url, Detail::Indexing(elsewhere));
                }
                if let Some(target) = site.by_url.get(canonical.as_str())
                    && target.status != Some(200)
                {
                    let broken = Finding::BrokenCanonical {
                        canonical: canonical.clone(),
                        canonical_answer: Answer::of(target),
                    };
                    issues.add("canonical-broken", url, Detail::Indexing(broken));
                }
            }
            Some(_) => {}
        }
        if html.canonical_count > 1 {
            let tag = Tag::Canonical;
            let count = html.canonical_count;
            issues.add("multiple-canonicals", url, Detail::Repeated { tag, count });
        }
        if page.noindex() {
            issues.add("noindex", url, Detail::None);
        }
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::analyze;
    use crate::checks::testing::*;
    use crate::model::Page;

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
        ]);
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
