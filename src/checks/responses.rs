//! What the server answers: errors, no answer at all, slowness, plain HTTP.

use serde::{Deserialize, Serialize};
use url::Url;

use super::resources::only_loaded;
use super::{Family, Issues, Need, ONLY_THE_PAGE, Severity, Site, rule};
use crate::detail::{Answer, Detail, LinkedFrom, Part, failure};
use crate::explanations::{Lang, responses as texts};
use crate::limits::{Limit, Unit};
use crate::model::Page;
use crate::saved::present;
use crate::urls;

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule(
            "broken-page",
            Severity::Error,
            &texts::BROKEN_PAGE,
            ONLY_THE_PAGE,
        ),
        rule(
            "fetch-error",
            Severity::Error,
            &texts::FETCH_ERROR,
            ONLY_THE_PAGE,
        ),
        rule(
            "broken-external-link",
            Severity::Warning,
            &texts::BROKEN_EXTERNAL_LINK,
            ONLY_THE_PAGE,
        ),
        rule(
            "http-page",
            Severity::Warning,
            &texts::HTTP_PAGE,
            ONLY_THE_PAGE,
        ),
        rule(
            "slow-response",
            Severity::Notice,
            &texts::SLOW_RESPONSE,
            &[Need::Limit(SLOW_MS)],
        ),
        rule(
            "unreadable-answer",
            Severity::Error,
            &texts::UNREADABLE_ANSWER,
            ONLY_THE_PAGE,
        ),
        rule(
            "no-404-status",
            Severity::Warning,
            &texts::NO_404_STATUS,
            ONLY_THE_PAGE,
        ),
    ],
    limits: &[SLOW_MS],
    check,
};

pub(crate) const SLOW_MS: Limit = Limit::new("slow_ms", 2000, Unit::Milliseconds);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Finding {
    Slow {
        response_ms: u64,
    },
    Unreadable {
        /// As the crawler recorded it.
        problem: String,
        #[serde(deserialize_with = "present")]
        linked_from: Option<LinkedFrom>,
    },
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        match self {
            Finding::Slow { response_ms } => {
                vec![Part::Text(format!("{} ms", lang.number(*response_ms)))]
            }
            Finding::Unreadable {
                problem,
                linked_from,
            } => {
                let mut parts = vec![Part::Text(failure(problem, lang).into_owned())];
                if let Some(from) = linked_from {
                    parts.push(Part::Text(format!("; {}", from.say(lang))));
                    parts.push(Part::Url(&from.example));
                }
                parts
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

    for page in site.crawl.pages.iter().filter(|p| p.is_unreadable()) {
        let unreadable = Finding::Unreadable {
            problem: page.error.clone().unwrap_or_default(),
            linked_from: site.linked_from(&page.url),
        };
        issues.add(
            "unreadable-answer",
            &page.url,
            Detail::Responses(unreadable),
        );
    }

    if let Some(page) = &site.crawl.missing_page
        && let Some(answer) = not_a_404(site, page)
    {
        // It is next to the start page, which can move: `/`, `/en/`…
        let site = Url::parse(&page.url).map(|url| url.origin().ascii_serialization());
        issues.add_about("no-404-status", site.ok().as_deref(), &page.url, answer);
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

/// What the site answers to an address that does not exist, when it is a page
/// as good as any other.
fn not_a_404(site: &Site, page: &Page) -> Option<Detail> {
    let redirect_to = page.redirect_to.as_deref().filter(|_| page.is_redirect());
    let wrong = match redirect_to {
        // To another language or to the version with HTTPS, the address goes
        // on, and what is there is not known: only one request is made.
        Some(target) => site
            .by_url
            .get(target)
            .is_some_and(|target| target.status == Some(200) && !target.noindex()),
        // With noindex it does no harm.
        None => page.status == Some(200) && !page.noindex(),
    };
    wrong.then(|| Detail::Answer {
        answer: Answer::of(page),
        redirect_to: redirect_to.map(String::from),
        linked_from: None,
    })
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
    fn an_answer_that_cannot_be_read_says_nothing_of_the_page() {
        let mut cut = good("https://a.com/cut");
        cut.error = Some("timed out".into());
        *cut.html.as_mut().unwrap() = Default::default();
        let mut unknown = good("https://a.com/zstd");
        unknown.error = Some("bad response body: unknown compression 'zstd'".into());
        unknown.html = None;
        let issues = analyze(&crawl(
            vec![good("https://a.com/"), cut, unknown],
            vec![link("https://a.com/", "https://a.com/zstd")],
        ));
        let found: Vec<_> = issues
            .iter()
            .map(|issue| (&*issue.code, issue.url.as_str(), issue.detail.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                ("unreadable-answer", "https://a.com/cut", "timed out"),
                (
                    "unreadable-answer",
                    "https://a.com/zstd",
                    "bad response body: unknown compression 'zstd'; linked from 1 page, \
                     e.g. https://a.com/"
                ),
            ]
        );
        assert_eq!(
            issues[1].data.phrase(Lang::Es),
            "está comprimida con «zstd», que no se ha pedido; enlazada desde 1 página: \
             https://a.com/"
        );
        assert_eq!(
            serde_json::to_value(&issues[0].data).unwrap(),
            json!({"problem": "timed out", "linked_from": null})
        );
    }

    #[test]
    fn what_is_answered_to_an_address_that_does_not_exist() {
        let missing = "https://a.com/none";
        let found = |page: Page| {
            let mut crawl = crawl(vec![good("https://a.com/")], vec![]);
            crawl.missing_page = Some(page);
            let issues = analyze(&crawl);
            assert!(issues.iter().all(|issue| issue.url == missing));
            let found = issues.iter().map(|i| format!("{} {}", i.code, i.detail));
            found.collect::<Vec<_>>().join(", ")
        };
        assert_eq!(found(good(missing)), "no-404-status 200");
        assert_eq!(
            found(redirect(missing, "https://a.com/")),
            "no-404-status 301 to https://a.com/"
        );
        // To another address that nobody knows what is in, or that says it well.
        assert_eq!(found(redirect(missing, "https://a.com/es/none")), "");
        for right in [404, 410, 403, 500] {
            assert_eq!(found(status(missing, right)), "", "{right}");
        }
        let mut hidden = good(missing);
        hidden.html.as_mut().unwrap().meta_robots = Some("noindex".into());
        assert_eq!(found(hidden), "");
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
