//! What the server answers: errors, no answer at all, slowness, plain HTTP.

use serde::Serialize;
use url::Url;

use super::resources::only_loaded;
use super::{Family, Issues, Severity, Site, rule};
use crate::detail::{Answer, Detail, Part};
use crate::explanations::{Lang, responses as texts};
use crate::limits::{Limit, Unit};
use crate::model::Page;
use crate::urls;

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule("broken-page", Severity::Error, &texts::BROKEN_PAGE),
        rule("fetch-error", Severity::Error, &texts::FETCH_ERROR),
        rule(
            "broken-external-link",
            Severity::Warning,
            &texts::BROKEN_EXTERNAL_LINK,
        ),
        rule("http-page", Severity::Warning, &texts::HTTP_PAGE),
        rule("slow-response", Severity::Notice, &texts::SLOW_RESPONSE),
    ],
    limits: &[SLOW_MS],
    check,
};

pub(crate) const SLOW_MS: Limit = Limit::new("slow_ms", 2000, Unit::Milliseconds);

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Finding {
    Slow { response_ms: u64 },
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        match self {
            Finding::Slow { response_ms } => {
                vec![Part::Text(format!("{} ms", lang.number(*response_ms)))]
            }
        }
    }
}

fn check(site: &Site, issues: &mut Issues) {
    // Those have their own rule: nobody links to them.
    let loaded = only_loaded(site);
    let visited = |page: &&Page| !loaded.contains(page.url.as_str());
    for page in site.crawl.pages.iter().filter(visited) {
        let code = match (page.internal, page.status) {
            (false, _) if page.is_broken() => "broken-external-link",
            (true, None) if !page.blocked_by_robots => "fetch-error",
            (true, Some(_)) if page.is_broken() => "broken-page",
            _ => continue,
        };
        issues.add(
            code,
            &page.url,
            Detail::Answer {
                answer: Answer::of(page),
                redirect_to: None,
                linked_from: site.linked_from(&page.url),
            },
        );
    }

    let slow_ms = site.limits.get(&SLOW_MS);
    for (page, _) in site.html_pages() {
        // Sites on one's own computer normally have no certificate.
        let local = || Url::parse(&page.url).is_ok_and(|url| urls::is_loopback(&url));
        if page.url.starts_with("http://") && !local() {
            issues.add("http-page", &page.url, Detail::None);
        }
        if let Some(response_ms) = page.response_ms.filter(|ms| *ms > slow_ms) {
            let slow = Finding::Slow { response_ms };
            issues.add("slow-response", &page.url, Detail::Responses(slow));
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::analyze;
    use crate::checks::testing::*;
    use crate::model::Edge;

    #[test]
    fn findings() {
        assert_said(&[
            (
                Detail::Responses(Finding::Slow { response_ms: 2400 }),
                "2400 ms",
                "2400 ms",
                json!({"response_ms": 2400}),
            ),
            (
                Detail::Responses(Finding::Slow {
                    response_ms: 12_400,
                }),
                "12400 ms",
                "12.400 ms",
                json!({"response_ms": 12400}),
            ),
        ]);
    }

    #[test]
    fn broken_page_names_its_source() {
        let issues = analyze(&crawl(
            vec![good("https://a.com/"), status("https://a.com/gone", 404)],
            vec![link("https://a.com/", "https://a.com/gone")],
        ));
        let issue = issues.iter().find(|i| i.code == "broken-page").unwrap();
        assert_eq!(issue.url, "https://a.com/gone");
        assert_eq!(issue.detail, "404; linked from 1 page, e.g. https://a.com/");
        assert_eq!(issue.severity, Severity::Error);
    }

    #[test]
    fn plain_http_is_reported_except_on_this_computer() {
        let found = |url: &str| codes(&analyze(&crawl(vec![good(url)], vec![])), url);
        assert_eq!(found("http://a.com/"), vec!["http-page"]);
        assert_eq!(found("http://localhost.a.com/"), vec!["http-page"]);
        for local in [
            "http://localhost:4173/",
            "http://shop.localhost/",
            "http://127.0.0.1:8080/",
            "http://127.1.2.3/",
            "http://[::1]:8080/",
        ] {
            assert!(found(local).is_empty(), "{local}");
        }
    }

    #[test]
    fn external_links_have_their_own_rule() {
        let mut external = status("https://other.com/x", 404);
        external.internal = false;
        let issues = analyze(&crawl(
            vec![good("https://a.com/"), external],
            vec![Edge {
                internal: false,
                ..link("https://a.com/", "https://other.com/x")
            }],
        ));
        assert_eq!(
            codes(&issues, "https://other.com/x"),
            vec!["broken-external-link"]
        );
    }
}
