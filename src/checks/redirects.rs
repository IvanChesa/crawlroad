//! Redirects, of the server and of the page (`meta refresh`): chains, loops and
//! links that go through one.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::resources::OTHERS_MAX;
use super::{Family, Issues, Need, ONLY_THE_PAGE, Severity, Site, linked_from, rule};
use crate::detail::{Answer, Detail, Part, also, cantidad, joined};
use crate::explanations::{Lang, redirects as texts};
use crate::model::{Edge, LinkKind, MetaRefresh, Page};

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule(
            "redirect-loop",
            Severity::Error,
            &texts::REDIRECT_LOOP,
            ONLY_THE_PAGE,
        ),
        rule(
            "redirect-chain",
            Severity::Warning,
            &texts::REDIRECT_CHAIN,
            ONLY_THE_PAGE,
        ),
        rule(
            "internal-redirect-link",
            Severity::Warning,
            &texts::INTERNAL_REDIRECT_LINK,
            &[Need::WholeSite],
        ),
        rule(
            "meta-refresh-loop",
            Severity::Error,
            &texts::META_REFRESH_LOOP,
            &[Need::WholeSite],
        ),
        rule(
            "meta-refresh",
            Severity::Warning,
            &texts::META_REFRESH,
            &[Need::WholeSite, Need::Rule("meta-refresh-loop")],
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
    Chain {
        hops: usize,
        redirect_path: Vec<String>,
    },
    Loop {
        redirect_path: Vec<String>,
    },
    /// Pages that send people to the same address after the same time. It is
    /// told on the first.
    Refresh {
        meta_refresh: MetaRefresh,
        /// How many do it.
        affected: usize,
        /// Some of the others.
        others: Vec<String>,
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
            Finding::Refresh {
                meta_refresh: MetaRefresh { seconds, url },
                affected,
                others,
            } => {
                let mut parts = vec![
                    Part::Text(match (lang, seconds) {
                        (Lang::En, 0) => "at once to ".into(),
                        (Lang::Es, 0) => "al momento, a ".into(),
                        (Lang::En, _) => format!("after {seconds} s to "),
                        (Lang::Es, _) => format!("a los {} s, a ", lang.number(*seconds)),
                    }),
                    Part::Url(url),
                ];
                parts.extend(also(*affected, others, lang));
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
        // The links to a loop lead nowhere, and the loop is reported.
        if !anchors.is_empty() && !way(page, &site.by_url, Page::sent_to).1 {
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
            let (chain, looped) = way(page, &site.by_url, redirect_of);
            settled.extend(&chain);
            let hops = chain.len() - 1;
            let redirect_path = owned(&chain);
            if looped {
                add_loop(issues, "redirect-loop", url, redirect_path);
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
    check_refreshes(site, issues);
}

/// Which loop it is, whatever leads into it: the first of its URLs, in
/// alphabetical order. `path` ends in the one that appears twice.
pub(crate) fn loop_of(path: &[String]) -> Option<&str> {
    let (repeated, path) = path.split_last()?;
    let urls = path.iter().skip_while(|url| *url != repeated);
    urls.min().map(String::as_str)
}

fn add_loop(issues: &mut Issues, code: &'static str, url: &str, redirect_path: Vec<String>) {
    let about = loop_of(&redirect_path).map(String::from);
    let found = Detail::Redirects(Finding::Loop { redirect_path });
    issues.add_about(code, about.as_deref(), url, found);
}

fn redirect_of(page: &Page) -> Option<&str> {
    page.redirect_to.as_deref().filter(|_| page.is_redirect())
}

/// The URLs that whoever asks for `page` goes through, up to the last one known,
/// when `next` says where each one sends them. In a loop, the last URL is the
/// first one that had already appeared, and the second value is true.
fn way<'a>(
    page: &'a Page,
    by_url: &HashMap<&'a str, &'a Page>,
    next: fn(&Page) -> Option<&str>,
) -> (Vec<&'a str>, bool) {
    let mut path = vec![page.url.as_str()];
    let mut current = page;
    while let Some(url) = next(current) {
        let looped = path.contains(&url);
        path.push(url);
        if looped {
            return (path, true);
        }
        match by_url.get(url) {
            Some(&page) => current = page,
            None => break,
        }
    }
    (path, false)
}

/// `urls`, which are a loop, from the first one of this site in alphabetical
/// order and back to it. `None` when they are all of other sites.
fn from_the_first<'a>(
    mut urls: Vec<&'a str>,
    by_url: &HashMap<&'a str, &'a Page>,
) -> Option<Vec<&'a str>> {
    let first = (0..urls.len())
        .filter(|&i| by_url[urls[i]].internal)
        .min_by_key(|&i| urls[i])?;
    urls.rotate_left(first);
    urls.push(urls[0]);
    Some(urls)
}

/// The pages that send people elsewhere with a meta refresh. One that only
/// reloads itself from time to time is not reported: that is how a page of
/// results or of news stays up to date.
fn check_refreshes(site: &Site, issues: &mut Issues) {
    let mut in_loop: HashSet<&str> = HashSet::new();
    let mut sent: BTreeMap<(&str, u32), Vec<&str>> = BTreeMap::new();
    let mut pages: Vec<(&Page, &MetaRefresh)> = site
        .crawl
        .pages
        .iter()
        .filter(|page| page.internal && page.status == Some(200))
        .filter_map(|page| Some((page, page.html.as_ref()?.meta_refresh.as_ref()?)))
        .collect();
    pages.sort_by_key(|(page, _)| page.url.as_str());
    for (page, refresh) in pages {
        let url = page.url.as_str();
        if in_loop.contains(url) {
            continue;
        }
        let (mut urls, looped) = way(page, &site.by_url, Page::sent_to);
        // One that only leads into a loop is not part of it.
        if looped && urls.last() == Some(&url) {
            urls.pop();
            in_loop.extend(&urls);
            if let Some(urls) = from_the_first(urls, &site.by_url) {
                add_loop(issues, "meta-refresh-loop", urls[0], owned(&urls));
            }
        } else if refresh.url != url {
            let to = (refresh.url.as_str(), refresh.seconds);
            sent.entry(to).or_default().push(url);
        }
    }
    for ((url, seconds), pages) in sent {
        let others = &pages[1..];
        let found = Finding::Refresh {
            meta_refresh: MetaRefresh {
                seconds,
                url: url.into(),
            },
            affected: pages.len(),
            others: owned(&others[..others.len().min(OTHERS_MAX)]),
        };
        let found = Detail::Redirects(found);
        issues.add_about("meta-refresh", Some(url), pages[0], found);
    }
}

fn owned(urls: &[&str]) -> Vec<String> {
    urls.iter().map(|url| url.to_string()).collect()
}

/// Report the redirect loops that no chain leads into: every URL in them is
/// the target of another one, or of itself. `settled` holds the URLs of the
/// chains already followed.
///
/// Each loop is reported once, on its first URL in alphabetical order:
/// the order of the pages changes when the site does.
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
        let (path, looped) = way(page, by_url, redirect_of);
        let known = path.iter().any(|url| settled.contains(url));
        settled.extend(&path);
        if !looped || known {
            continue;
        }
        // Leave out whatever comes before the loop, and the repeated URL.
        let (repeated, path) = path.split_last().expect("a path is never empty");
        let urls = path.iter().copied().skip_while(|url| url != repeated);
        // A loop entirely on other sites is not this site's to fix.
        if let Some(urls) = from_the_first(urls.collect(), by_url) {
            add_loop(issues, "redirect-loop", urls[0], owned(&urls));
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::testing::*;
    use crate::checks::{Issue, analyze};
    use crate::model::HtmlData;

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
            (
                Detail::Redirects(Finding::Refresh {
                    meta_refresh: to(0, "https://a.com/new"),
                    affected: 1,
                    others: vec![],
                }),
                "at once to https://a.com/new",
                "al momento, a https://a.com/new",
                json!({
                    "meta_refresh": {"seconds": 0, "url": "https://a.com/new"},
                    "affected": 1, "others": []
                }),
            ),
            (
                Detail::Redirects(Finding::Refresh {
                    meta_refresh: to(5, "https://a.com/new"),
                    affected: 4,
                    others: path(),
                }),
                "after 5 s to https://a.com/new; also https://a.com/1, https://a.com/2 and 1 more",
                "a los 5 s, a https://a.com/new; también https://a.com/1, https://a.com/2 y 1 más",
                json!({
                    "meta_refresh": {"seconds": 5, "url": "https://a.com/new"},
                    "affected": 4, "others": ["https://a.com/1", "https://a.com/2"]
                }),
            ),
        ]);
    }

    fn to(seconds: u32, url: &str) -> MetaRefresh {
        let url = url.into();
        MetaRefresh { seconds, url }
    }

    /// A page with nothing in it but its meta refresh.
    fn refresh(url: &str, seconds: u32, target: &str) -> Page {
        let mut page = good(url);
        page.html = Some(HtmlData {
            meta_refresh: Some(to(seconds, target)),
            ..HtmlData::default()
        });
        page
    }

    /// Everything that is said, without the host.
    fn said(pages: Vec<Page>, edges: Vec<Edge>) -> Vec<(String, String, String)> {
        let short = |text: &str| text.replace("https://a.com", "");
        analyze(&crawl(pages, edges))
            .iter()
            .map(|i| (i.code.to_string(), short(&i.url), short(&i.detail)))
            .collect()
    }

    fn one(code: &str, url: &str, detail: &str) -> Vec<(String, String, String)> {
        vec![(code.into(), url.into(), detail.into())]
    }

    #[test]
    fn meta_refresh_to_another_url() {
        // Nobody reads the page: that it has no title does not matter.
        let new = || good("https://a.com/new");
        assert_eq!(
            said(
                vec![refresh("https://a.com/old", 0, "https://a.com/new"), new()],
                vec![]
            ),
            one("meta-refresh", "/old", "at once to /new")
        );
        // With a wait, they do.
        let mut slow = good("https://a.com/old");
        slow.html.as_mut().unwrap().meta_refresh = Some(to(5, "https://a.com/new"));
        assert_eq!(
            said(vec![slow.clone(), new()], vec![]),
            one("meta-refresh", "/old", "after 5 s to /new")
        );
        slow.html.as_mut().unwrap().title = None;
        assert!(
            codes(&analyze(&crawl(vec![slow], vec![])), "https://a.com/old")
                .contains(&"missing-title".to_string())
        );
        // A page of results that updates itself.
        let mut live = good("https://a.com/live");
        live.html.as_mut().unwrap().meta_refresh = Some(to(30, "https://a.com/live"));
        assert_eq!(said(vec![live], vec![]), []);
    }

    #[test]
    fn the_refreshes_of_a_template_are_one_finding() {
        let old = |path: &str, target: &str| {
            refresh(
                &format!("https://a.com/{path}"),
                0,
                &format!("https://a.com/{target}"),
            )
        };
        let pages = vec![
            old("d", ""),
            old("c", ""),
            old("b", "other"),
            old("a", ""),
            old("e", ""),
        ];
        let mut expected = one("meta-refresh", "/a", "at once to /; also /c, /d and 1 more");
        expected.extend(one("meta-refresh", "/b", "at once to /other"));
        assert_eq!(said(pages, vec![]), expected);
    }

    #[test]
    fn a_meta_refresh_that_never_ends() {
        let at_once = |from: &str, target: &str| {
            refresh(
                &format!("https://a.com/{from}"),
                0,
                &format!("https://a.com/{target}"),
            )
        };
        // To itself, and by itself: the page still counts as one.
        let mut itself = good("https://a.com/x");
        itself.html.as_mut().unwrap().meta_refresh = Some(to(0, "https://a.com/x"));
        assert_eq!(
            said(vec![itself], vec![]),
            one("meta-refresh-loop", "/x", "/x -> /x")
        );
        // Through others, once, whatever the order.
        let mut pages = vec![at_once("b", "c"), at_once("c", "a"), at_once("a", "b")];
        for _ in 0..pages.len() {
            pages.rotate_left(1);
            assert_eq!(
                said(pages.clone(), vec![]),
                one("meta-refresh-loop", "/a", "/a -> /b -> /c -> /a")
            );
        }
        // With a redirect of the server in it, and a page that leads into it.
        // The links to the redirect do not work: they are not told to.
        let mut redirect = redirect("https://a.com/m", "https://a.com/n");
        redirect.in_sitemap = false;
        let pages = vec![redirect, at_once("n", "m"), at_once("in", "n")];
        let mut expected = one("meta-refresh-loop", "/m", "/m -> /n -> /m");
        expected.extend(one("meta-refresh", "/in", "at once to /n"));
        let edges = vec![link("https://a.com/", "https://a.com/m")];
        assert_eq!(said(pages, edges), expected);
        // With a wait in between, there is time to read it.
        let pages = vec![
            at_once("a", "b"),
            refresh("https://a.com/b", 9, "https://a.com/a"),
        ];
        let codes: Vec<_> = said(pages, vec![]).into_iter().map(|said| said.0).collect();
        assert!(!codes.contains(&"meta-refresh-loop".to_string()));
    }

    #[test]
    fn links_to_a_loop_are_not_links_that_work() {
        let pages = vec![
            redirect("https://a.com/x", "https://a.com/y"),
            redirect("https://a.com/y", "https://a.com/x"),
            redirect("https://a.com/in", "https://a.com/x"),
            redirect("https://a.com/self", "https://a.com/self"),
            redirect("https://a.com/old", "https://a.com/"),
            good("https://a.com/"),
        ];
        let links = ["x", "y", "in", "self", "old"];
        let edges = links.map(|to| link("https://a.com/", &format!("https://a.com/{to}")));
        let issues = analyze(&crawl(pages, edges.to_vec()));
        let linked: Vec<_> = issues
            .iter()
            .filter(|issue| issue.code == "internal-redirect-link")
            .map(|issue| issue.url.as_str())
            .collect();
        assert_eq!(linked, ["https://a.com/old"]);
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
