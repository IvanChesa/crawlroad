//! The same page at several addresses: upper and lower case, a slash at the end,
//! parameters that change nothing.
//!
//! An address is not judged by how it looks: upper case, a slash or a parameter
//! are fine while the page has only that address. What these rules look for is
//! the second address, when both answer and both can be indexed. One that
//! redirects to the other, or that has it as its canonical, is already solved.
//!
//! The cause is usually one for the whole site, such as how the server treats
//! the final slash, so each rule is told once for each host.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use url::Url;

use super::resources::OTHERS_MAX;
use super::{Family, Issues, Need, Severity, Site, rule};
use crate::detail::{Detail, LinkedFrom, Part, also};
use crate::explanations::{Lang, addresses as texts};
use crate::model::{HtmlData, LinkKind, Page};

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule(
            CASE,
            Severity::Warning,
            &texts::CASE_DUPLICATE,
            &[Need::WholeSite],
        ),
        rule(
            SLASH,
            Severity::Warning,
            &texts::TRAILING_SLASH_DUPLICATE,
            &[Need::WholeSite],
        ),
        rule(
            PARAMETERS,
            Severity::Warning,
            &texts::PARAMETER_DUPLICATE,
            &[Need::WholeSite],
        ),
        rule(
            "tracked-internal-link",
            Severity::Warning,
            &texts::TRACKED_INTERNAL_LINK,
            &[Need::WholeSite],
        ),
    ],
    limits: &[],
    check,
};

pub(super) const CASE: &str = "case-duplicate";
pub(super) const SLASH: &str = "trailing-slash-duplicate";
pub(super) const PARAMETERS: &str = "parameter-duplicate";

/// What campaigns and advertisers add to an address to know where a visit comes
/// from, in lower case. No page looks at them to decide what it shows.
#[rustfmt::skip]
const TRACKING: &[&str] = &[
    // Google, Microsoft, Meta, TikTok, X, LinkedIn, Pinterest, Yandex.
    "gclid", "gclsrc", "dclid", "gbraid", "wbraid", "srsltid", "_ga", "_gl", "msclkid", "fbclid",
    "igshid", "ttclid", "twclid", "li_fat_id", "epik", "yclid",
    // Mailchimp, HubSpot, Marketo.
    "mc_cid", "mc_eid", "_hsenc", "_hsmi", "hsctatracking", "mkt_tok",
];
/// The ones that are a family: Google Analytics, Matomo and Piwik.
const TRACKING_STARTS: &[&str] = &["utm_", "mtm_", "matomo_", "pk_", "piwik_"];

/// The usual names of a session, in lower case. Not `sid`, which can be a
/// section or a shop.
#[rustfmt::skip]
const SESSION: &[&str] = &[
    "phpsessid", "jsessionid", "sessionid", "session_id", "sessid", "cfid", "cftoken", "oscsid",
    "zenid",
];
const SESSION_STARTS: &[&str] = &["aspsessionid"];

/// Combinations of names that are tried to find a page without some of its
/// parameters. A normal page has a few; one that takes any name would make it
/// slow.
const COMBINATIONS_MAX: usize = 100;

/// Parameters that are named in a finding.
const NAMED_MAX: usize = 5;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Finding {
    /// URLs that are another address of a page. It is told on the first.
    Copies {
        same_as: String,
        /// The parameters that make them different, when it is that. Those of
        /// all of them.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        parameters: Vec<String>,
        /// How many there are.
        affected: usize,
        /// Some of the others.
        others: Vec<String>,
    },
    /// URLs with tracking parameters that the site links to. It is told on the
    /// one with links from more pages.
    Tracked {
        linked_from: LinkedFrom,
        affected: usize,
        others: Vec<String>,
    },
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        match self {
            Finding::Copies {
                same_as,
                parameters,
                affected,
                others,
            } => {
                let mut parts = vec![
                    Part::Text(match lang {
                        Lang::En => "same page as ".into(),
                        Lang::Es => "la misma página que ".into(),
                    }),
                    Part::Url(same_as),
                ];
                parts.extend(also(*affected, others, lang));
                for (i, name) in parameters.iter().take(NAMED_MAX).enumerate() {
                    parts.push(Part::Text(match (i, lang) {
                        (0, Lang::En) => "; parameters that change nothing: ".into(),
                        (0, Lang::Es) => "; parámetros que no cambian nada: ".into(),
                        _ => ", ".into(),
                    }));
                    parts.push(Part::Quote(name));
                }
                if parameters.len() > NAMED_MAX {
                    parts.push(Part::Text("…".into()));
                }
                parts
            }
            Finding::Tracked {
                linked_from,
                affected,
                others,
            } => {
                let mut parts = vec![
                    Part::Text(linked_from.say(lang)),
                    Part::Url(&linked_from.example),
                ];
                parts.extend(also(*affected, others, lang));
                parts
            }
        }
    }
}

/// Another address of a page.
pub(super) struct Copy<'a> {
    /// The address that seems to be the right one.
    of: &'a str,
    /// The rule that tells it.
    code: &'static str,
    /// The parameters that `of` does not have.
    parameters: Vec<&'a str>,
}

fn is_known(name: &str, names: &[&str], starts: &[&str]) -> bool {
    let name = name.to_ascii_lowercase();
    names.contains(&name.as_str()) || starts.iter().any(|start| name.starts_with(start))
}

fn is_tracking(name: &str) -> bool {
    is_known(name, TRACKING, TRACKING_STARTS)
}

/// Whether the page is the same whatever the value of this parameter.
fn is_noise(name: &str) -> bool {
    is_tracking(name) || is_known(name, SESSION, SESSION_STARTS)
}

/// The parameters of a query: name and value, as they are written.
fn parameters(url: &str) -> impl Iterator<Item = (&str, &str)> {
    let query = url.split_once('?').map_or("", |(_, query)| query);
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| pair.split_once('=').unwrap_or((pair, "")))
}

fn has_tracking(url: &str) -> bool {
    parameters(url).any(|(name, _)| is_tracking(name))
}

type Parameters<'a> = Vec<(&'a str, &'a str)>;

/// An indexable page, with its address in pieces.
struct Address<'a> {
    page: &'a Page,
    html: &'a HtmlData,
    path: &'a str,
    /// The parameters that could change the page, by name: their order does not
    /// matter.
    parameters: Parameters<'a>,
    /// The names of the ones that never do.
    noise: Vec<&'a str>,
}

impl<'a> Address<'a> {
    fn new(page: &'a Page, html: &'a HtmlData) -> Self {
        let address = page.url.split('?').next().unwrap_or_default();
        let host = address.find("://").map_or(0, |at| at + 3);
        let path = address[host..].find('/');
        let path = path.map_or("", |at| &address[host + at..]);
        // Java writes the session in the path: /shop;jsessionid=1A2B?id=3.
        let named = |text: &'a str| text.split('=').next().filter(|name| is_noise(name));
        let (path, session) = match path.split_once(';') {
            Some((before, after)) if named(after).is_some() => (before, named(after)),
            _ => (path, None),
        };
        let (noise, mut others): (Parameters, Parameters) =
            parameters(&page.url).partition(|(name, _)| is_noise(name));
        // The ones with the same name keep their order, which can matter.
        others.sort_by_key(|(name, _)| *name);
        let noise = noise.into_iter().map(|(name, _)| name);
        Self {
            page,
            html,
            path,
            parameters: others,
            noise: session.into_iter().chain(noise).collect(),
        }
    }

    /// The path as the ones that are compared have it.
    fn place(&self) -> String {
        self.path.trim_end_matches('/').to_ascii_lowercase()
    }

    fn names(&self) -> BTreeSet<&'a str> {
        self.parameters.iter().map(|(name, _)| *name).collect()
    }

    /// The text of the page, when it has any.
    fn text(&self) -> Option<&'a str> {
        (self.html.word_count > 0).then_some(self.html.content_hash.as_str())
    }

    /// What two answers of the same page have in common, even if their text has
    /// the time, or a list that changes.
    fn heading(&self) -> Option<(&'a str, &'a [String])> {
        let title = self.html.title.as_deref()?;
        (!self.html.h1.is_empty()).then_some((title, self.html.h1.as_slice()))
    }

    fn copy_of(&self, original: &Address<'a>) -> Copy<'a> {
        let code = if self.path.trim_end_matches('/') != original.path.trim_end_matches('/') {
            CASE
        } else if self.path != original.path {
            SLASH
        } else {
            PARAMETERS
        };
        let more = self.parameters.iter();
        let more = more.filter(|pair| !original.parameters.contains(pair));
        Copy {
            of: &original.page.url,
            code,
            parameters: more
                .map(|(name, _)| *name)
                .chain(self.noise.iter().copied())
                .collect(),
        }
    }
}

/// The URLs that are another address of a page, among those that a search engine
/// could index. Only the ones whose rule is on: if nothing else tells about them,
/// the rules on duplicates do.
///
/// Two addresses are the same page when they only differ in upper case, final
/// slash, order of the parameters and parameters that never change a page, and
/// they have the same text, or the same title and headings. Any other parameter
/// has to prove it: the page without it is there, with exactly the same text.
pub(super) fn copies<'a>(site: &Site<'a>) -> HashMap<&'a str, Copy<'a>> {
    let mut places: HashMap<(String, String), Vec<Address<'a>>> = HashMap::new();
    for (page, html) in site.indexable_pages() {
        let address = Address::new(page, html);
        let place = (host(&page.url), address.place());
        places.entry(place).or_default().push(address);
    }

    let off = &site.crawl.settings.disabled_rules;
    let mut copies = HashMap::new();
    for mut addresses in places.into_values().filter(|places| places.len() > 1) {
        // First the one that seems right: the shortest query, the one that the
        // site gives to search engines, the most linked.
        addresses.sort_by_cached_key(|address| {
            let url = address.page.url.as_str();
            let from = site.linked_from(url).map_or(0, |from| from.pages);
            (
                address.parameters.len() + address.noise.len(),
                !address.page.in_sitemap,
                Reverse(from),
                address.path.bytes().any(|b| b.is_ascii_uppercase()),
                url,
            )
        });
        let name_sets: BTreeSet<_> = addresses.iter().map(Address::names).collect();
        let mut by_text: HashMap<(&str, Parameters), &Address> = HashMap::new();
        let mut by_heading: HashMap<(_, Parameters), &Address> = HashMap::new();
        for address in &addresses {
            let (text, heading) = (address.text(), address.heading());
            let parameters = &address.parameters;
            let same = text.and_then(|text| by_text.get(&(text, parameters.clone())));
            let alike = heading.and_then(|heading| by_heading.get(&(heading, parameters.clone())));
            let without_some = || {
                let names = address.names();
                let fewer =
                    |set: &&BTreeSet<&str>| set.len() < names.len() && set.is_subset(&names);
                name_sets
                    .iter()
                    .take(COMBINATIONS_MAX)
                    .filter(fewer)
                    .find_map(|set| {
                        let kept = parameters.iter().filter(|(name, _)| set.contains(name));
                        by_text.get(&(text?, kept.copied().collect()))
                    })
            };
            if let Some(original) = same.or(alike).or_else(without_some) {
                let copy = address.copy_of(original);
                if !off.iter().any(|off| off == copy.code) {
                    copies.insert(address.page.url.as_str(), copy);
                }
                continue;
            }
            if let Some(text) = text {
                by_text.insert((text, parameters.clone()), address);
            }
            if let Some(heading) = heading {
                by_heading.insert((heading, parameters.clone()), address);
            }
        }
    }
    copies
}

/// The host of a URL of the site, with its scheme and port.
fn host(url: &str) -> String {
    Url::parse(url).map_or_else(|_| url.into(), |url| url.origin().ascii_serialization())
}

fn check(site: &Site, issues: &mut Issues) {
    let mut groups: BTreeMap<(&str, String), Vec<(&str, &Copy)>> = BTreeMap::new();
    for (url, copy) in &site.copies {
        let group = groups.entry((copy.code, host(url))).or_default();
        group.push((url, copy));
    }
    for ((code, host), mut group) in groups {
        group.sort_by_key(|(url, _)| *url);
        let (url, first) = group[0];
        // The other two rules say it all.
        let names = group.iter().filter(|_| code == PARAMETERS);
        let names: BTreeSet<&str> = names
            .flat_map(|(_, copy)| copy.parameters.iter().copied())
            .collect();
        let found = Finding::Copies {
            same_as: first.of.into(),
            parameters: names.into_iter().map(String::from).collect(),
            affected: group.len(),
            others: some_of(group.iter().skip(1).map(|(url, _)| *url)),
        };
        let found = Detail::Addresses(found);
        issues.add_about(first.code, Some(&host), url, found);
    }
    check_links(site, issues);
}

fn some_of<'a>(others: impl Iterator<Item = &'a str>) -> Vec<String> {
    others.take(OTHERS_MAX).map(String::from).collect()
}

/// The links of the site to itself with tracking parameters.
fn check_links(site: &Site, issues: &mut Issues) {
    let mut hosts: BTreeMap<String, BTreeMap<&str, BTreeSet<&str>>> = BTreeMap::new();
    let mut fine: HashSet<&str> = HashSet::new();
    let links = site.crawl.edges.iter();
    for edge in links.filter(|edge| edge.internal && edge.kind == LinkKind::Anchor) {
        let url = edge.to.as_str();
        if fine.contains(url) {
            continue;
        }
        // If it is broken, or a redirect takes them away, there is already
        // something that says to change the link.
        let told = site.by_url.get(url).is_some_and(|page| {
            let to = page.redirect_to.as_deref();
            page.is_broken() || (page.is_redirect() && to.is_some_and(|to| !has_tracking(to)))
        });
        if told || !has_tracking(url) {
            fine.insert(url);
            continue;
        }
        let targets = hosts.entry(host(url)).or_default();
        targets.entry(url).or_default().insert(&edge.from);
    }
    for (host, targets) in hosts {
        let mut targets: Vec<(&str, BTreeSet<&str>)> = targets.into_iter().collect();
        targets.sort_by_key(|(url, from)| (Reverse(from.len()), *url));
        let (url, from) = &targets[0];
        let found = Finding::Tracked {
            linked_from: LinkedFrom {
                pages: from.len(),
                example: from.first().copied().unwrap_or_default().into(),
            },
            affected: targets.len(),
            others: some_of(targets.iter().skip(1).map(|(url, _)| *url)),
        };
        let found = Detail::Addresses(found);
        issues.add_about("tracked-internal-link", Some(&host), url, found);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::testing::*;
    use crate::checks::{Issue, analyze};
    use crate::model::{Edge, MetaRefresh};

    type Said = (String, String, String);

    /// A page that shows the same as every other with the same `shown`.
    fn showing(url: &str, shown: &str) -> Page {
        let mut page = good(url);
        let html = page.html.as_mut().unwrap();
        html.title = Some(format!("A page of the site: {shown}"));
        html.description = Some(format!("{shown}. ").repeat(80 / shown.len()));
        html.h1 = vec![shown.into()];
        html.content_hash = shown.into();
        page
    }

    fn at(paths: &[&str]) -> Vec<Page> {
        let page = |path: &&str| showing(&format!("https://a.com{path}"), "the same shoes");
        paths.iter().map(page).collect()
    }

    /// Rule, URL and detail of what is said, without the host nor the notices.
    fn said(issues: &[Issue]) -> Vec<Said> {
        let issues = issues.iter().filter(|i| i.severity != Severity::Notice);
        issues
            .map(|issue| {
                let short = |text: &str| text.replace("https://a.com", "");
                (
                    issue.code.to_string(),
                    short(&issue.url),
                    short(&issue.detail),
                )
            })
            .collect()
    }

    fn found(pages: Vec<Page>) -> Vec<Said> {
        said(&analyze(&crawl(pages, vec![])))
    }

    fn one(code: &str, url: &str, detail: &str) -> Vec<Said> {
        vec![(code.into(), url.into(), detail.into())]
    }

    #[test]
    fn findings() {
        let copies = |parameters: &[&str], affected, others: &[&str]| {
            Detail::Addresses(Finding::Copies {
                same_as: "https://a.com/p".into(),
                parameters: parameters.iter().map(ToString::to_string).collect(),
                affected,
                others: others.iter().map(ToString::to_string).collect(),
            })
        };
        assert_said(&[
            (
                copies(&[], 1, &[]),
                "same page as https://a.com/p",
                "la misma página que https://a.com/p",
                json!({"same_as": "https://a.com/p", "affected": 1, "others": []}),
            ),
            (
                copies(&["ref"], 3, &["https://a.com/1", "https://a.com/2"]),
                "same page as https://a.com/p; also https://a.com/1 and https://a.com/2; \
                 parameters that change nothing: ref",
                "la misma página que https://a.com/p; también https://a.com/1 y https://a.com/2; \
                 parámetros que no cambian nada: ref",
                json!({
                    "same_as": "https://a.com/p", "parameters": ["ref"], "affected": 3,
                    "others": ["https://a.com/1", "https://a.com/2"]
                }),
            ),
            (
                copies(&["a", "b", "c", "d", "e", "f"], 2, &["https://a.com/1"]),
                "same page as https://a.com/p; also https://a.com/1; parameters that change \
                 nothing: a, b, c, d, e…",
                "la misma página que https://a.com/p; también https://a.com/1; parámetros que no \
                 cambian nada: a, b, c, d, e…",
                json!({
                    "same_as": "https://a.com/p", "parameters": ["a", "b", "c", "d", "e", "f"],
                    "affected": 2, "others": ["https://a.com/1"]
                }),
            ),
            (
                Detail::Addresses(Finding::Tracked {
                    linked_from: LinkedFrom {
                        pages: 12_000,
                        example: "https://a.com/".into(),
                    },
                    affected: 12_000,
                    others: vec!["https://a.com/1".into(), "https://a.com/2".into()],
                }),
                "linked from 12000 pages, e.g. https://a.com/; also https://a.com/1, \
                 https://a.com/2 and 11997 more",
                "enlazada desde 12.000 páginas, por ejemplo https://a.com/; también \
                 https://a.com/1, https://a.com/2 y 11.997 más",
                json!({
                    "linked_from": {"pages": 12000, "example": "https://a.com/"},
                    "affected": 12000, "others": ["https://a.com/1", "https://a.com/2"]
                }),
            ),
        ]);
    }

    /// It is said once, and the rules on duplicates do not repeat it.
    #[test]
    fn the_same_page_at_two_addresses() {
        for (first, second, code, names) in [
            ("/shoes", "/Shoes", CASE, ""),
            ("/caf%c3%a9", "/caf%C3%A9", CASE, ""),
            ("/shoes", "/shoes/", SLASH, ""),
            ("/shoes?a=1&b=2", "/shoes?b=2&a=1", PARAMETERS, ""),
            ("/p", "/p?utm_source=x", PARAMETERS, "utm_source"),
            ("/p?fbclid=1", "/p?fbclid=2", PARAMETERS, "fbclid"),
            ("/p?id=3", "/p?PHPSESSID=9f&id=3", PARAMETERS, "PHPSESSID"),
            ("/p?id=3", "/p;jsessionid=1A?id=3", PARAMETERS, "jsessionid"),
            // Any other, when the page without it has the same text.
            ("/p", "/p?from=menu", PARAMETERS, "from"),
            (
                "/p?id=3",
                "/p?from=menu&id=3&pos=1",
                PARAMETERS,
                "from, pos",
            ),
        ] {
            let mut detail = format!("same page as {first}");
            if !names.is_empty() {
                detail.push_str(&format!("; parameters that change nothing: {names}"));
            }
            for paths in [[first, second], [second, first]] {
                assert_eq!(found(at(&paths)), one(code, second, &detail));
            }
        }
    }

    #[test]
    fn a_site_with_one_cause_gets_one_finding() {
        let mut pages = Vec::new();
        for shown in ["boots", "caps", "gloves", "hats", "shoes"] {
            for slash in ["", "/"] {
                pages.push(showing(&format!("https://a.com/{shown}{slash}"), shown));
            }
        }
        let detail = "same page as /boots; also /caps/, /gloves/ and 2 more";
        assert_eq!(found(pages.clone()), one(SLASH, "/boots/", detail));
        pages.reverse();
        assert_eq!(found(pages), one(SLASH, "/boots/", detail));
    }

    #[test]
    fn text_that_changes_does_not_hide_a_copy() {
        let mut pages = at(&["/p", "/p/", "/p?utm_source=x", "/p?color=red"]);
        for (i, page) in pages.iter_mut().enumerate() {
            let html = page.html.as_mut().unwrap();
            html.content_hash = format!("with the time: {i}");
            html.description = Some(format!("{i} ").repeat(50));
        }
        // An unknown parameter may be what changed the text.
        let shared = |path: &str| format!("shared with 1 other page, e.g. {path}");
        let tracked = "same page as /p; parameters that change nothing: utm_source";
        let mut expected = one("duplicate-title", "/p", &shared("/p?color=red"));
        expected.extend(one("duplicate-title", "/p?color=red", &shared("/p")));
        expected.extend(one(SLASH, "/p/", "same page as /p"));
        expected.extend(one(PARAMETERS, "/p?utm_source=x", tracked));
        assert_eq!(found(pages), expected);
    }

    #[test]
    fn what_is_not_the_same_page() {
        // Upper case, a slash or a parameter alone are fine.
        for path in ["/Shoes", "/shoes/", "/shoes?id=3", "/shoes?utm_source=x"] {
            assert_eq!(found(at(&[path])), [], "{path}");
        }
        // Pages that only look alike in their address.
        let pages = vec![
            showing("https://a.com/x/aB3", "a photo"),
            showing("https://a.com/x/Ab3", "a song"),
            showing("https://a.com/list?page=1", "one"),
            showing("https://a.com/list?page=2", "two"),
        ];
        assert_eq!(found(pages), []);
        // Without the page that has no parameter there is no way to know what
        // `id` does. It is what it always was: pages with the same text.
        let codes: BTreeSet<String> = found(at(&["/p?id=1", "/p?id=2"]))
            .into_iter()
            .map(|(code, _, _)| code)
            .collect();
        let duplicates = [
            "duplicate-content",
            "duplicate-description",
            "duplicate-title",
        ];
        assert!(codes.iter().eq(duplicates), "{codes:?}");
    }

    #[test]
    fn an_address_that_is_already_solved() {
        const GOOD: &str = "https://a.com/shoes";
        let solved = |change: fn(&mut Page)| {
            let mut pages = at(&["/shoes", "/shoes/", "/Shoes", "/shoes?utm_source=x"]);
            for page in &mut pages[1..] {
                page.in_sitemap = false;
                change(page);
            }
            found(pages)
        };
        let canonical = solved(|page| {
            page.html.as_mut().unwrap().canonical = Some(GOOD.into());
        });
        assert_eq!(canonical, []);
        assert_eq!(solved(|page| *page = redirect(&page.url, GOOD)), []);
        let noindex = solved(|page| page.x_robots_tag = Some("noindex".into()));
        assert_eq!(noindex, []);
        let refreshed = solved(|page| {
            let (seconds, url) = (0, GOOD.into());
            page.html.as_mut().unwrap().meta_refresh = Some(MetaRefresh { seconds, url });
        });
        let codes: Vec<&str> = refreshed.iter().map(|(code, _, _)| code.as_str()).collect();
        assert_eq!(codes, ["meta-refresh"]);
    }

    /// The address to keep: the one in the sitemap, the one with more links.
    #[test]
    fn the_right_address() {
        let mut pages = at(&["/shoes", "/shoes/"]);
        pages[0].in_sitemap = false;
        assert_eq!(found(pages), one(SLASH, "/shoes", "same page as /shoes/"));
        let to = "https://a.com/Shoes";
        let links = vec![link("https://a.com/", to), link("https://a.com/a", to)];
        let issues = analyze(&crawl(at(&["/shoes", "/Shoes"]), links));
        assert_eq!(said(&issues), one(CASE, "/shoes", "same page as /Shoes"));
    }

    #[test]
    fn with_its_rule_off_it_is_a_duplicate() {
        let mut crawl = crawl(at(&["/shoes", "/shoes/"]), vec![]);
        crawl.settings.disabled_rules = vec![SLASH.into()];
        assert_eq!(
            codes(&analyze(&crawl), "https://a.com/shoes"),
            [
                "duplicate-title",
                "duplicate-description",
                "duplicate-content"
            ]
        );
    }

    #[test]
    fn links_with_tracking() {
        let tracked = "https://a.com/shoes?utm_source=home&utm_medium=banner";
        let mut handled = showing(tracked, "shoes");
        handled.html.as_mut().unwrap().canonical = Some("https://a.com/shoes".into());
        let pages = vec![
            showing("https://a.com/shoes", "shoes"),
            handled,
            status("https://a.com/gone?utm_source=a", 404),
            redirect("https://a.com/old?utm_source=a", "https://a.com/shoes"),
        ];
        let mut edges = Vec::new();
        for (to, from) in [
            (tracked, &["", "a", "b"][..]),
            ("https://a.com/caps?id=3&GCLID=1", &["a"]),
            ("https://a.com/caps?id=3", &["a", "b", "c", "d"]),
            // These have something else to say about them.
            ("https://a.com/gone?utm_source=a", &["a"]),
            ("https://a.com/old?utm_source=a", &["a"]),
        ] {
            edges.extend(
                from.iter()
                    .map(|from| link(&format!("https://a.com/{from}"), to)),
            );
        }
        // This is what they are for.
        edges.push(Edge {
            internal: false,
            ..link("https://a.com/a", "https://b.com/?utm_source=a")
        });
        let mut found = said(&analyze(&crawl(pages, edges)));
        found.retain(|(code, _, _)| code == "tracked-internal-link");
        assert_eq!(
            found,
            one(
                "tracked-internal-link",
                "/shoes?utm_source=home&utm_medium=banner",
                "linked from 3 pages, e.g. /; also /caps?id=3&GCLID=1"
            )
        );
    }
}
