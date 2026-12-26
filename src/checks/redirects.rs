//! Redirects: chains, loops and links that go through one.

use std::collections::{HashMap, HashSet};

use serde::Serialize;

use super::{Family, Issues, Severity, Site, linked_from, rule};
use crate::detail::{Answer, Detail, Part, cantidad, joined};
use crate::explanations::{Lang, redirects as texts};
use crate::model::{Edge, LinkKind, Page};

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule("redirect-loop", Severity::Error, &texts::REDIRECT_LOOP),
        rule("redirect-chain", Severity::Warning, &texts::REDIRECT_CHAIN),
        rule(
            "internal-redirect-link",
            Severity::Warning,
            &texts::INTERNAL_REDIRECT_LINK,
        ),
    ],
    limits: &[],
    check,
};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Finding {
    Loop {
        redirect_path: Vec<String>,
    },
    Chain {
        hops: usize,
        redirect_path: Vec<String>,
    },
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        match self {
            Finding::Loop { redirect_path } => joined(redirect_path, " -> "),
            Finding::Chain {
                hops,
                redirect_path,
            } => {
                let mut parts = vec![Part::Text(match lang {
                    Lang::En => format!("{hops} hops: "),
                    Lang::Es => format!("{}: ", cantidad(*hops, "salto", "saltos")),
                })];
                parts.extend(joined(redirect_path, " -> "));
                parts
            }
        }
    }
}

fn check(site: &Site, issues: &mut Issues) {
    // URLs of the redirect chains already followed.
    let mut settled: HashSet<&str> = HashSet::new();
    let redirects = |page: &&Page| page.internal && page.is_redirect();
    for page in site.crawl.pages.iter().filter(redirects) {
        let url = page.url.as_str();
        let anchors: Vec<&Edge> = site
            .inlinks(url)
            .iter()
            .copied()
            .filter(|e| e.kind == LinkKind::Anchor)
            .collect();
        if !anchors.is_empty() {
            issues.add(
                "internal-redirect-link",
                url,
                Detail::Answer {
                    answer: Answer::of(page),
                    redirect_to: page.redirect_to.clone(),
                    linked_from: linked_from(&anchors),
                },
            );
        }
        // Report each chain once, from its first URL.
        if !site.redirect_targets.contains(url) {
            let (chain, looped) = redirect_path(page, &site.by_url);
            settled.extend(&chain);
            let hops = chain.len() - 1;
            let redirect_path = owned(&chain);
            if looped {
                let found = Finding::Loop { redirect_path };
                issues.add("redirect-loop", url, Detail::Redirects(found));
            } else if hops >= 2 {
                let found = Finding::Chain {
                    hops,
                    redirect_path,
                };
                issues.add("redirect-chain", url, Detail::Redirects(found));
            }
        }
    }
    closed_loops(&site.crawl.pages, &site.by_url, settled, issues);
}

/// The URLs a redirect goes through, from `page` to the last one known.
/// In a loop, the last URL is the first one that had already appeared.
fn redirect_path<'a>(page: &'a Page, by_url: &HashMap<&'a str, &'a Page>) -> (Vec<&'a str>, bool) {
    let mut path = vec![page.url.as_str()];
    let mut current = page;
    while let Some(next) = current.redirect_to.as_deref() {
        let looped = path.contains(&next);
        path.push(next);
        if looped {
            return (path, true);
        }
        match by_url.get(next) {
            Some(&next_page) if next_page.is_redirect() => current = next_page,
            _ => break,
        }
    }
    (path, false)
}

fn owned(urls: &[&str]) -> Vec<String> {
    urls.iter().map(|url| url.to_string()).collect()
}

/// Report the redirect loops that no chain leads into: every URL in them is
/// the target of another one, or of itself. `settled` holds the URLs of the
/// chains already followed.
///
/// Each loop is reported once, on its first URL in alphabetical order: the
/// order of the pages changes from one crawl to the next.
fn closed_loops<'a>(
    pages: &'a [Page],
    by_url: &HashMap<&'a str, &'a Page>,
    mut settled: HashSet<&'a str>,
    issues: &mut Issues,
) {
    for page in pages.iter().filter(|p| p.internal && p.is_redirect()) {
        if settled.contains(page.url.as_str()) {
            continue;
        }
        let (path, looped) = redirect_path(page, by_url);
        let known = path.iter().any(|url| settled.contains(url));
        settled.extend(&path);
        if !looped || known {
            continue;
        }
        // Leave out whatever comes before the loop, and the repeated URL.
        let (repeated, path) = path.split_last().expect("a path is never empty");
        let mut urls: Vec<&str> = path
            .iter()
            .copied()
            .skip_while(|url| url != repeated)
            .collect();
        let first = (0..urls.len())
            .filter(|&i| by_url[urls[i]].internal)
            .min_by_key(|&i| urls[i]);
        // A loop entirely on other sites is not this site's to fix.
        if let Some(first) = first {
            urls.rotate_left(first);
            urls.push(urls[0]);
            let redirect_path = owned(&urls);
            let found = Finding::Loop { redirect_path };
            issues.add("redirect-loop", urls[0], Detail::Redirects(found));
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::testing::*;
    use crate::checks::{Issue, analyze};

    /// URL and detail of each `redirect-loop`.
    fn loops(issues: &[Issue]) -> Vec<(&str, &str)> {
        issues
            .iter()
            .filter(|i| i.code == "redirect-loop")
            .map(|i| (i.url.as_str(), i.detail.as_str()))
            .collect()
    }

    #[test]
    fn findings() {
        assert_said(&[
            (
                Detail::Redirects(Finding::Loop {
                    redirect_path: path(),
                }),
                "https://a.com/1 -> https://a.com/2",
                "https://a.com/1 -> https://a.com/2",
                json!({"redirect_path": ["https://a.com/1", "https://a.com/2"]}),
            ),
            (
                Detail::Redirects(Finding::Chain {
                    hops: 2,
                    redirect_path: path(),
                }),
                "2 hops: https://a.com/1 -> https://a.com/2",
                "2 saltos: https://a.com/1 -> https://a.com/2",
                json!({"hops": 2, "redirect_path": ["https://a.com/1", "https://a.com/2"]}),
            ),
        ]);
    }

    #[test]
    fn redirect_chain_is_reported_once_from_its_start() {
        let mut target = good("https://a.com/new");
        target.depth = Some(1);
        let mut first = redirect("https://a.com/old", "https://a.com/mid");
        first.in_sitemap = true;
        let issues = analyze(&crawl(
            vec![
                good("https://a.com/"),
                first,
                redirect("https://a.com/mid", "https://a.com/new"),
                target,
            ],
            vec![link("https://a.com/", "https://a.com/old")],
        ));
        let chains: Vec<_> = issues
            .iter()
            .filter(|i| i.code == "redirect-chain")
            .collect();
        assert_eq!(chains.len(), 1);
        assert_eq!(
            chains[0].detail,
            "2 hops: https://a.com/old -> https://a.com/mid -> https://a.com/new"
        );
        assert_eq!(
            codes(&issues, "https://a.com/old"),
            vec![
                "sitemap-non-200",
                "redirect-chain",
                "internal-redirect-link"
            ]
        );
        assert!(codes(&issues, "https://a.com/mid").is_empty());
    }

    #[test]
    fn redirect_loop_is_reported_from_the_url_that_leads_into_it() {
        // "a" would come first among the URLs of the loop.
        let issues = analyze(&crawl(
            vec![
                redirect("https://a.com/a", "https://a.com/b"),
                redirect("https://a.com/b", "https://a.com/a"),
                redirect("https://a.com/in", "https://a.com/a"),
            ],
            vec![link("https://a.com/", "https://a.com/a")],
        ));
        assert_eq!(
            loops(&issues),
            vec![(
                "https://a.com/in",
                "https://a.com/in -> https://a.com/a -> https://a.com/b -> https://a.com/a"
            )]
        );
        assert!(issues.iter().all(|i| i.code != "redirect-chain"));
    }

    #[test]
    fn redirect_loop_without_a_way_in_is_reported_once() {
        // Whatever order the pages were crawled in.
        let mut pages = vec![
            redirect("https://a.com/y", "https://a.com/z"),
            redirect("https://a.com/z", "https://a.com/x"),
            redirect("https://a.com/x", "https://a.com/y"),
        ];
        for _ in 0..pages.len() {
            pages.rotate_left(1);
            let issues = analyze(&crawl(
                pages.clone(),
                vec![link("https://a.com/", "https://a.com/y")],
            ));
            assert_eq!(
                loops(&issues),
                vec![(
                    "https://a.com/x",
                    "https://a.com/x -> https://a.com/y -> https://a.com/z -> https://a.com/x"
                )]
            );
            assert!(issues.iter().all(|i| i.code != "redirect-chain"));
        }
    }

    #[test]
    fn redirect_to_itself_is_a_loop() {
        let issues = analyze(&crawl(
            vec![
                redirect("https://a.com/self", "https://a.com/self"),
                // A second loop, to check that each one gets its own issue.
                redirect("https://a.com/x", "https://a.com/y"),
                redirect("https://a.com/y", "https://a.com/x"),
            ],
            vec![],
        ));
        assert_eq!(
            loops(&issues),
            vec![
                (
                    "https://a.com/self",
                    "https://a.com/self -> https://a.com/self"
                ),
                (
                    "https://a.com/x",
                    "https://a.com/x -> https://a.com/y -> https://a.com/x"
                ),
            ]
        );
    }

    #[test]
    fn redirect_loop_through_another_site() {
        let external = |url: &str, to: &str| Page {
            internal: false,
            ..redirect(url, to)
        };

        // Reported on the URL that belongs to this site.
        let issues = analyze(&crawl(
            vec![
                redirect("https://b.com/x", "https://a.com/x"),
                external("https://a.com/x", "https://b.com/x"),
            ],
            vec![],
        ));
        assert_eq!(
            loops(&issues),
            vec![(
                "https://b.com/x",
                "https://b.com/x -> https://a.com/x -> https://b.com/x"
            )]
        );

        // The only way in is a URL of another site, which gets no issues of
        // this kind: the loop is still reported, without what comes before.
        let issues = analyze(&crawl(
            vec![
                external("https://b.com/out", "https://a.com/in"),
                redirect("https://a.com/in", "https://a.com/x"),
                redirect("https://a.com/x", "https://a.com/x"),
            ],
            vec![],
        ));
        assert_eq!(
            loops(&issues),
            vec![("https://a.com/x", "https://a.com/x -> https://a.com/x")]
        );
    }
}
