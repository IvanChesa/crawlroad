//! The pages of the site joined by their links, and the link score.
//!
//! The link score says how much the links of the site point to each page. It is
//! PageRank with the links of the crawl and nothing else, written so that any
//! page can be checked by hand:
//!
//! ```text
//! score = 0.15 + 0.85 × (what its links bring + what the pages without links share out)
//! ```
//!
//! - Each page that links to it brings its own score divided by the number of
//!   pages it links to.
//! - The pages that link to none share out their score among all: the sum of
//!   their scores divided by the number of pages.
//!
//! The scores of a site add up to its number of pages, so the average is 1.
//!
//! What counts: the HTML pages of the site that answered 200, whether or not
//! they can be indexed, and the `<a>` links between two different ones. Several
//! links from one page to another count once, and a link to a redirect counts for
//! the page at its end. `nofollow` links do not count: neither the ones with
//! `rel="nofollow"` nor those of a page whose meta robots or `X-Robots-Tag` says
//! it.

use std::collections::HashMap;

use crate::detail::LinkedFrom;
use crate::model::{Edge, LinkKind, Page};

/// The share of a score that comes from links: the usual one in PageRank.
const DAMPING: f64 = 0.85;
/// It stops when no score changes by more than this…
const PRECISION: f64 = 1e-9;
/// …which takes fewer rounds than these, whatever the site.
const MAX_ROUNDS: usize = 200;
/// Redirects followed to find where a link ends. No browser nor search engine
/// goes further.
const MAX_HOPS: usize = 20;

pub struct LinkGraph<'a> {
    /// The pages, by address: the order they were crawled in changes from one
    /// crawl to the next, and nothing here can depend on it.
    pages: Vec<&'a Page>,
    /// The position in `pages` of the page each URL leads to, itself or through
    /// redirects.
    leads_to: HashMap<&'a str, usize>,
    /// Whether the links of each page count.
    follows: Vec<bool>,
    /// The pages each one links to.
    links: Vec<Vec<usize>>,
}

impl<'a> LinkGraph<'a> {
    pub fn new(crawled: &'a [Page], edges: &'a [Edge]) -> Self {
        let mut pages: Vec<&Page> = crawled.iter().filter(|page| is_node(page)).collect();
        pages.sort_unstable_by(|a, b| a.url.cmp(&b.url));
        let position: HashMap<&str, usize> = pages
            .iter()
            .enumerate()
            .map(|(i, page)| (page.url.as_str(), i))
            .collect();
        let redirects: HashMap<&str, &str> = crawled
            .iter()
            .filter(|page| page.is_redirect())
            .filter_map(|page| Some((page.url.as_str(), page.redirect_to.as_deref()?)))
            .collect();

        let mut leads_to = position.clone();
        for &from in redirects.keys() {
            let mut url = from;
            for _ in 0..MAX_HOPS {
                let Some(next) = redirects.get(url) else {
                    break;
                };
                url = next;
                if let Some(&page) = position.get(url) {
                    leads_to.insert(from, page);
                    break;
                }
            }
        }

        let mut graph = Self {
            follows: pages.iter().map(|page| !page.nofollow()).collect(),
            links: vec![Vec::new(); pages.len()],
            pages,
            leads_to,
        };
        for edge in edges {
            if let Some((from, to)) = graph.counted(edge) {
                graph.links[from].push(to);
            }
        }
        for links in &mut graph.links {
            links.sort_unstable();
            links.dedup();
        }
        graph
    }

    fn ends(&self, edge: &Edge) -> Option<(usize, usize)> {
        if edge.kind != LinkKind::Anchor {
            return None;
        }
        let from = *self.leads_to.get(edge.from.as_str())?;
        let to = *self.leads_to.get(edge.to.as_str())?;
        (from != to).then_some((from, to))
    }

    fn counted(&self, edge: &Edge) -> Option<(usize, usize)> {
        let followed = !edge.nofollow || edge.also_followed;
        self.ends(edge)
            .filter(|&(from, _)| followed && self.follows[from])
    }

    /// The page that `edge` leads to, if it is an `<a>` to another page of the
    /// site.
    pub fn target(&self, edge: &Edge) -> Option<&'a str> {
        self.ends(edge).map(|(_, to)| self.pages[to].url.as_str())
    }

    /// Whether `edge` counts for the link score.
    pub fn counts(&self, edge: &Edge) -> bool {
        self.counted(edge).is_some()
    }

    /// The pages whose links to each page count, by address. The ones with
    /// none are not here.
    pub fn linked_from(&self) -> HashMap<&'a str, LinkedFrom> {
        let mut linked: HashMap<&str, LinkedFrom> = HashMap::new();
        for (from, links) in self.links.iter().enumerate() {
            for &to in links {
                linked
                    .entry(&self.pages[to].url)
                    .or_insert_with(|| LinkedFrom {
                        pages: 0,
                        example: self.pages[from].url.clone(),
                    })
                    .pages += 1;
            }
        }
        linked
    }

    /// The link score of each page, by address.
    pub fn scores(&self) -> HashMap<&'a str, f64> {
        let mut scores = vec![1.0; self.pages.len()];
        for _ in 0..MAX_ROUNDS {
            let mut brought = vec![0.0; scores.len()];
            let mut shared = 0.0;
            for (score, links) in scores.iter().zip(&self.links) {
                if links.is_empty() {
                    shared += score / scores.len() as f64;
                }
                for &to in links {
                    brought[to] += score / links.len() as f64;
                }
            }
            let next: Vec<f64> = brought
                .iter()
                .map(|brought| 1.0 - DAMPING + DAMPING * (brought + shared))
                .collect();
            let changed = scores
                .iter()
                .zip(&next)
                .any(|(old, new)| (old - new).abs() > PRECISION);
            scores = next;
            if !changed {
                break;
            }
        }
        let urls = self.pages.iter().map(|page| page.url.as_str());
        urls.zip(scores).collect()
    }
}

/// The pages that were read.
fn is_node(page: &Page) -> bool {
    page.internal && page.status == Some(200) && page.html.is_some()
}

/// Write down the link score of each page, with two decimals.
pub(crate) fn set_scores(pages: &mut [Page], edges: &[Edge]) {
    let scores: HashMap<String, f64> = LinkGraph::new(pages, edges)
        .scores()
        .into_iter()
        .map(|(url, score)| (url.to_string(), (score * 100.0).round() / 100.0))
        .collect();
    for page in pages {
        page.link_score = scores.get(&page.url).copied();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::testing::{good, link, redirect, status};

    fn url(path: &str) -> String {
        format!("https://a.com{path}")
    }

    fn edge(from: &str, to: &str) -> Edge {
        link(&url(from), &url(to))
    }

    fn scored(mut pages: Vec<Page>, edges: &[Edge]) -> Vec<(String, Option<f64>)> {
        set_scores(&mut pages, edges);
        pages.sort_by(|a, b| a.url.cmp(&b.url));
        let short = |page: Page| page.url.trim_start_matches("https://a.com").to_string();
        pages
            .into_iter()
            .map(|page| (page.link_score, page))
            .map(|(score, page)| (short(page), score))
            .collect()
    }

    fn pages(paths: &[&str]) -> Vec<Page> {
        paths.iter().map(|path| good(&url(path))).collect()
    }

    /// The example of README.md.
    #[test]
    fn a_site_that_can_be_worked_out_by_hand() {
        let edges = [
            edge("/", "/shop"),
            edge("/", "/blog"),
            edge("/shop", "/"),
            edge("/blog", "/"),
        ];
        assert_eq!(
            scored(pages(&["/", "/blog", "/shop"]), &edges),
            [
                ("/".into(), Some(1.46)),
                ("/blog".into(), Some(0.77)),
                ("/shop".into(), Some(0.77)),
            ]
        );
    }

    /// Every score is what the formula says of the others, and they add up to
    /// the number of pages, with pages that link to none as well.
    #[test]
    fn the_formula_holds() {
        let paths: Vec<String> = (0..30).map(|i| format!("/{i}")).collect();
        let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
        let pages = pages(&paths);
        // Pages 0 to 24 link here and there; the last five, nowhere.
        let edges: Vec<Edge> = (0..25)
            .flat_map(|i| (1..=1 + i % 4).map(move |k| (i, (i * k + 7 * k) % 30)))
            .map(|(from, to)| edge(paths[from], paths[to]))
            .collect();
        let graph = LinkGraph::new(&pages, &edges);
        let scores = graph.scores();
        let total: f64 = scores.values().sum();
        assert!((total - 30.0).abs() < 1e-6, "{total}");
        let shared: f64 = (0..30)
            .filter(|&i| graph.links[i].is_empty())
            .map(|i| scores[graph.pages[i].url.as_str()])
            .sum::<f64>()
            / 30.0;
        assert!(shared > 0.0);
        for (i, page) in graph.pages.iter().enumerate() {
            let brought: f64 = (0..30)
                .filter(|&from| graph.links[from].contains(&i))
                .map(|from| scores[graph.pages[from].url.as_str()] / graph.links[from].len() as f64)
                .sum();
            let expected = 0.15 + 0.85 * (brought + shared);
            assert!((scores[page.url.as_str()] - expected).abs() < 1e-6);
        }
    }

    #[test]
    fn the_order_of_the_crawl_does_not_matter() {
        let paths: Vec<String> = (0..200).map(|i| format!("/{i}")).collect();
        let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
        let mut edges: Vec<Edge> = (0..1000)
            .map(|i| edge(paths[i * 7 % 200], paths[(i * i + 3) % 190]))
            .collect();
        let first = scored(pages(&paths), &edges);
        edges.reverse();
        edges.rotate_left(313);
        let mut other = paths.clone();
        other.rotate_left(77);
        assert_eq!(scored(pages(&other), &edges), first);
    }

    #[test]
    fn what_counts() {
        let mut silent = good(&url("/silent"));
        silent.x_robots_tag = Some("nofollow".into());
        let mut crawled = pages(&["/", "/a", "/b", "/c"]);
        crawled.extend([
            silent,
            redirect(&url("/old"), &url("/older")),
            redirect(&url("/older"), &url("/a")),
            redirect(&url("/loop"), &url("/loop2")),
            redirect(&url("/loop2"), &url("/loop")),
            status(&url("/gone"), 404),
        ]);
        let nofollow = |to: &str, also_followed| Edge {
            nofollow: true,
            also_followed,
            ..edge("/", to)
        };
        let edges = [
            edge("/", "/a"),
            // The same page again, through two redirects.
            edge("/", "/old"),
            nofollow("/b", false),
            nofollow("/c", true),
            // Themselves, not pages, not followed.
            edge("/a", "/a"),
            edge("/a", "/old"),
            edge("/", "/loop"),
            edge("/", "/gone"),
            edge("/", "/logo.png"),
            edge("/silent", "/b"),
            Edge {
                kind: LinkKind::Image,
                ..edge("/", "/b")
            },
        ];
        let graph = LinkGraph::new(&crawled, &edges);
        let counted: Vec<bool> = edges.iter().map(|edge| graph.counts(edge)).collect();
        assert_eq!(counted[..4], [true, true, false, true]);
        assert!(!counted[4..].contains(&true), "{counted:?}");
        // The ones that do not count lead somewhere all the same.
        assert_eq!(graph.target(&edges[1]), Some(url("/a").as_str()));
        assert_eq!(graph.target(&edges[2]), Some(url("/b").as_str()));
        assert_eq!(graph.target(&edges[7]), None);

        let linked = graph.linked_from();
        assert_eq!(linked.len(), 2);
        assert_eq!(linked[url("/a").as_str()].pages, 1);
        assert_eq!(linked[url("/a").as_str()].example, url("/"));

        // Only the pages that were read have a score.
        let scores = scored(crawled.clone(), &edges);
        let with: Vec<&str> = scores
            .iter()
            .filter(|(_, score)| score.is_some())
            .map(|(path, _)| path.as_str())
            .collect();
        assert_eq!(with, ["/", "/a", "/b", "/c", "/silent"]);
    }
}
