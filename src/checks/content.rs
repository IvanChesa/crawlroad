//! What a page shows: headings, text, images.
//!
//! The rules about text look at the text that a page has of its own: without
//! menus nor footer ([`crate::main_text`]) and without the blocks that most
//! pages of the site repeat ([`own_texts`]).

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::addresses::{CASE, PARAMETERS, SLASH};
use super::{Family, Issues, Need, ONLY_THE_PAGE, Severity, Site, duplicates, rule};
use crate::detail::{Detail, LinkedFrom, Part, Tag, cantidad, plural};
use crate::explanations::{Lang, content as texts};
use crate::limits::{Limit, Unit};
use crate::main_text::hash_of;
use crate::model::{HtmlData, Page};
use crate::saved::present;
use crate::urls::split_page_number;
use crate::{not_found, similar};

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule(
            "duplicate-content",
            Severity::Warning,
            &texts::DUPLICATE_CONTENT,
            &[
                Need::WholeSite,
                Need::Rule(CASE),
                Need::Rule(SLASH),
                Need::Rule(PARAMETERS),
                Need::Rule(SOFT_404),
            ],
        ),
        rule(
            "missing-h1",
            Severity::Warning,
            &texts::MISSING_H1,
            ONLY_THE_PAGE,
        ),
        rule(
            "image-missing-alt",
            Severity::Warning,
            &texts::IMAGE_MISSING_ALT,
            ONLY_THE_PAGE,
        ),
        rule(
            "multiple-h1",
            Severity::Notice,
            &texts::MULTIPLE_H1,
            ONLY_THE_PAGE,
        ),
        rule(
            SOFT_404,
            Severity::Warning,
            &texts::SOFT_404,
            &[Need::WholeSite],
        ),
        rule(
            NEAR_DUPLICATE,
            Severity::Warning,
            &texts::NEAR_DUPLICATE_CONTENT,
            &[
                Need::Limit(NEAR_DUPLICATE_PERCENT),
                Need::Limit(WORDS_MIN),
                Need::WholeSite,
                Need::Rule(CASE),
                Need::Rule(SLASH),
                Need::Rule(PARAMETERS),
                Need::Rule(SOFT_404),
            ],
        ),
        rule(
            "thin-content",
            Severity::Notice,
            &texts::THIN_CONTENT,
            &[
                Need::Limit(WORDS_MIN),
                Need::WholeSite,
                Need::Rule(SOFT_404),
            ],
        ),
    ],
    limits: &[NEAR_DUPLICATE_PERCENT, WORDS_MIN],
    check,
};

const SOFT_404: &str = "soft-404";
const NEAR_DUPLICATE: &str = "near-duplicate-content";

pub(crate) const NEAR_DUPLICATE_PERCENT: Limit =
    Limit::new("near_duplicate_percent", 90, Unit::Percent);
/// Pages with less text than this are not compared either: there is too little
/// to tell them apart.
pub(crate) const WORDS_MIN: Limit = Limit::new("words_min", 50, Unit::Number);

/// A block that the start page and at least half of the pages have is not what
/// any of them is about. On a site with fewer pages than this, there is no way
/// to tell.
const REPEATED_MIN: usize = 3;

/// An error page says little else. With more text of its own than this, a page
/// is talking about errors.
const ERROR_WORDS_MAX: usize = 100;
/// And when neither its title nor its heading say it, only its text, with more
/// than this.
const ERROR_WORDS_MAX_IN_TEXT: usize = 40;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Finding {
    ImagesMissingAlt {
        images_missing_alt: usize,
        image_count: usize,
    },
    Thin {
        own_words: usize,
    },
    NearDuplicate {
        /// How much of the text of each page is in the other, of 100.
        same_percent: u64,
        example: String,
        /// How many more are like one of these.
        other_pages: usize,
    },
    Soft404 {
        /// The words with which it says that what was asked for is not there.
        #[serde(deserialize_with = "present")]
        says: Option<String>,
        /// Without them: the address that does not exist and gets this same
        /// page.
        #[serde(deserialize_with = "present")]
        same_as: Option<String>,
        #[serde(deserialize_with = "present")]
        linked_from: Option<LinkedFrom>,
    },
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        match self {
            Finding::ImagesMissingAlt {
                images_missing_alt: missing,
                image_count: count,
            } => vec![Part::Text(match lang {
                Lang::En => format!("{missing} of {}", plural(*count, "image")),
                Lang::Es => format!(
                    "{} de {}",
                    lang.number(*missing),
                    cantidad(*count, "imagen", "imágenes")
                ),
            })],
            Finding::Thin { own_words } => vec![Part::Text(match (lang, own_words) {
                (Lang::En, 0) => "no text of its own".into(),
                (Lang::Es, 0) => "sin texto propio".into(),
                (Lang::En, n) => format!("{} of its own", plural(*n, "word")),
                (Lang::Es, n) => cantidad(*n, "palabra propia", "palabras propias"),
            })],
            Finding::NearDuplicate {
                same_percent,
                example,
                other_pages,
            } => {
                let percent = lang.percent(*same_percent);
                let mut parts = vec![
                    Part::Text(match lang {
                        Lang::En => format!("{percent} the same text as "),
                        Lang::Es => format!("el {percent} del texto es el mismo que en "),
                    }),
                    Part::Url(example),
                ];
                if *other_pages > 0 {
                    parts.push(Part::Text(match (lang, other_pages) {
                        (Lang::En, n) => format!("; {} like them", plural(*n, "more page")),
                        (Lang::Es, 1) => "; hay otra página parecida".into(),
                        (Lang::Es, n) => {
                            format!("; hay otras {} páginas parecidas", lang.number(*n))
                        }
                    }));
                }
                parts
            }
            Finding::Soft404 {
                says,
                same_as,
                linked_from,
            } => {
                let mut parts = Vec::new();
                if let Some(says) = says {
                    let (before, after) = match lang {
                        Lang::En => ("says “", "”"),
                        Lang::Es => ("dice «", "»"),
                    };
                    parts.push(Part::Text(before.into()));
                    parts.push(Part::Quote(says));
                    parts.push(Part::Text(after.into()));
                }
                if let Some(url) = same_as {
                    parts.push(Part::Text(match lang {
                        Lang::En => "the same page as at an address that does not exist, ".into(),
                        Lang::Es => "la misma página que en una dirección que no existe, ".into(),
                    }));
                    parts.push(Part::Url(url));
                }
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
    for (page, html) in site.html_pages() {
        let url = page.url.as_str();
        match html.h1.len() {
            0 => issues.add("missing-h1", url, Detail::None),
            1 => {}
            count => {
                let tag = Tag::H1;
                issues.add("multiple-h1", url, Detail::Repeated { tag, count });
            }
        }
        if html.images_missing_alt > 0 {
            let images = Finding::ImagesMissingAlt {
                images_missing_alt: html.images_missing_alt,
                image_count: html.image_count,
            };
            issues.add("image-missing-alt", url, Detail::Content(images));
        }
    }

    let mut texts = own_texts(site);
    let errors = if issues.is_on(SOFT_404) {
        check_soft_404(site, &texts, issues)
    } else {
        HashSet::new()
    };
    // What is said of the error pages is enough.
    let crawled = |page: &Page| site.by_url.contains_key(page.url.as_str());
    texts.retain(|text| {
        let error = errors.contains(text.page.url.as_str());
        !error && crawled(text.page) && text.page.indexability().0
    });
    duplicates(site, issues, "duplicate-content", false, |page, html| {
        let known = html.word_count == 0 || errors.contains(page.url.as_str());
        (!known).then(|| html.content_hash.clone())
    });

    let words_min = site.limits.get(&WORDS_MIN);
    let (thin, enough): (Vec<OwnText>, Vec<OwnText>) = texts
        .into_iter()
        .partition(|text| (text.words.len() as u64) < words_min);
    for text in thin {
        // The last page of a list can have a single item.
        if split_page_number(&text.page.url).1.unwrap_or(1) < 2 {
            let own_words = text.words.len();
            let thin = Detail::Content(Finding::Thin { own_words });
            issues.add("thin-content", &text.page.url, thin);
        }
    }
    if issues.is_on(NEAR_DUPLICATE) {
        check_near_duplicates(site, enough, issues);
    }
}

/// The text that a page has of its own.
struct OwnText<'a> {
    page: &'a Page,
    html: &'a HtmlData,
    words: Vec<u32>,
}

/// The text of each page without the blocks that surround it on most pages of
/// the site, whatever their tag. If the site has several languages, each one
/// has its own menus.
///
/// The start page has to have the block too. That tells a menu from the text
/// of a template: the pages "Plumber in Madrid", "Plumber in Seville"… can be
/// most of the site, and what they repeat is their text. Without following links
/// there may be no start page, so nothing is taken out.
fn own_texts<'a>(site: &Site<'a>) -> Vec<OwnText<'a>> {
    let mut by_language: HashMap<String, Vec<(&Page, &HtmlData)>> = HashMap::new();
    for (page, html) in site.html_pages() {
        by_language
            .entry(language(html))
            .or_default()
            .push((page, html));
    }
    let has_start = site.crawl.settings.mode.follows_links();
    let repeated: HashMap<String, HashSet<u64>> = by_language
        .into_iter()
        .filter(|_| has_start)
        .map(|(language, pages)| (language, repeated_blocks(&pages)))
        .collect();
    site.html_pages()
        .chain(site.crawl.missing_page.iter().filter_map(|page| {
            let html = page.html.as_ref()?;
            (page.status == Some(200) && page.error.is_none()).then_some((page, html))
        }))
        .map(|(page, html)| {
            let repeated = repeated.get(&language(html));
            let is_own =
                |block: &&[u32]| !repeated.is_some_and(|all| all.contains(&hash_of(block)));
            let own = html.main_text.blocks().filter(is_own);
            let words = own.flatten().copied().collect();
            OwnText { page, html, words }
        })
        .collect()
}

/// `es` in `es-MX`; empty when the page does not say it.
fn language(html: &HtmlData) -> String {
    let lang = html.lang.as_deref().unwrap_or_default();
    let language = lang.split(['-', '_']).next().unwrap_or_default();
    language.to_ascii_lowercase()
}

/// The blocks that at least half of `pages` have, among them the start page:
/// the closest one to the start of the crawl and, of these, the most linked.
fn repeated_blocks(pages: &[(&Page, &HtmlData)]) -> HashSet<u64> {
    let start = pages.iter().min_by(|(a, _), (b, _)| {
        let depth = |page: &Page| page.depth.unwrap_or(u32::MAX);
        let score = |page: &Page| page.link_score.unwrap_or(0.0);
        depth(a)
            .cmp(&depth(b))
            .then(score(b).total_cmp(&score(a)))
            .then(a.url.cmp(&b.url))
    });
    let Some((_, start)) = start else {
        return HashSet::new();
    };
    // On how many pages each one is, and the last of them.
    let mut found: HashMap<u64, (usize, usize)> = HashMap::new();
    for block in start.main_text.blocks() {
        found.insert(hash_of(block), (0, usize::MAX));
    }
    for (i, (_, html)) in pages.iter().enumerate() {
        for block in html.main_text.blocks() {
            if let Some((times, last)) = found.get_mut(&hash_of(block))
                && *last != i
            {
                (*times, *last) = (*times + 1, i);
            }
        }
    }
    let least = pages.len().div_ceil(2).max(REPEATED_MIN);
    found.retain(|_, (times, _)| *times >= least);
    found.into_keys().collect()
}

/// Report the pages that say that they are not there, and return them.
fn check_soft_404<'a>(
    site: &Site<'a>,
    texts: &[OwnText<'a>],
    issues: &mut Issues,
) -> HashSet<&'a str> {
    let missing = site.crawl.missing_page.as_ref().map(|page| &page.url);
    let is_missing = |text: &&OwnText| Some(&text.page.url) == missing;
    // With noindex it does no harm: when the status cannot be changed, that is
    // the way to do it.
    let pages: Vec<&OwnText> = texts
        .iter()
        .filter(|text| !is_missing(text) && !text.page.noindex())
        .collect();

    // The ones that are what the site gives to an address that does not exist.
    // If the start page is, or most of them are, that is not an error page: it
    // is an application that draws them all with JavaScript.
    let same: HashSet<&str> = texts
        .iter()
        .find(is_missing)
        .filter(|missing| !missing.words.is_empty())
        .map(|missing| {
            let same = pages.iter().filter(|text| is_same_page(text, missing));
            same.map(|text| text.page.url.as_str()).collect()
        })
        .filter(|same: &HashSet<&str>| {
            let start = pages.iter().find(|text| text.page.depth == Some(0));
            same.len() * 2 < pages.len()
                && !start.is_some_and(|start| same.contains(start.page.url.as_str()))
        })
        .unwrap_or_default();

    let mut found = HashSet::new();
    for text in pages {
        let url = text.page.url.as_str();
        let says = says_not_found(text);
        if says.is_none() && !same.contains(url) {
            continue;
        }
        let soft_404 = Finding::Soft404 {
            same_as: missing.filter(|_| says.is_none()).cloned(),
            says,
            linked_from: site.linked_from(url),
        };
        issues.add(SOFT_404, url, Detail::Content(soft_404));
        found.insert(url);
    }
    found
}

/// Whether the two are the same page, except for something small, such as the
/// address that was asked for.
fn is_same_page(a: &OwnText, b: &OwnText) -> bool {
    a.html.title == b.html.title
        && (a.words == b.words
            || similar::percent(&a.words, &b.words) >= NEAR_DUPLICATE_PERCENT.default)
}

/// The words with which a page says that what was asked for is not there, when
/// it says little else.
fn says_not_found(text: &OwnText) -> Option<String> {
    if text.words.len() > ERROR_WORDS_MAX {
        return None;
    }
    let html = text.html;
    let headings = || html.h1.iter().chain(&html.title);
    if let Some(says) = headings().find_map(|heading| not_found::sentence(heading)) {
        return Some(says);
    }
    let named = headings().any(|heading| not_found::is_named_in(heading));
    let in_text = html.not_found.as_ref()?;
    (named || text.words.len() <= ERROR_WORDS_MAX_IN_TEXT).then(|| in_text.clone())
}

fn check_near_duplicates(site: &Site, mut texts: Vec<OwnText>, issues: &mut Issues) {
    // Always in the same order, whatever came first in the crawl.
    texts.sort_by_key(|text| (text.page.depth.unwrap_or(u32::MAX), &text.page.url));
    // Another address of a page is not another page: `addresses` tells about those.
    texts.retain(|text| !site.copies.contains_key(text.page.url.as_str()));
    // One of each group of identical pages: `duplicate-content` has the others.
    let mut seen = HashSet::new();
    texts.retain(|text| seen.insert(&text.html.content_hash));

    let lists: Vec<_> = texts
        .iter()
        .map(|text| split_page_number(&text.page.url))
        .collect();
    let versions: Vec<HashSet<&str>> = texts
        .iter()
        .map(|text| text.page.hreflang().map(|(_, to)| &*to.href).collect())
        .collect();
    // Two pages of a list, and the same page for two countries, are alike and
    // that is right.
    let apart = |a: usize, b: usize| {
        let ((list_a, page_a), (list_b, page_b)) = (&lists[a], &lists[b]);
        list_a == list_b && page_a.or(*page_b).is_some()
            || versions[a].contains(texts[b].page.url.as_str())
            || versions[b].contains(texts[a].page.url.as_str())
    };
    let words: Vec<&[u32]> = texts.iter().map(|text| &*text.words).collect();
    let least = site.limits.get(&NEAR_DUPLICATE_PERCENT);
    let found = similar::find(&words, least, apart);
    for (text, found) in texts.iter().zip(found) {
        if let Some(found) = found {
            let near = Finding::NearDuplicate {
                same_percent: found.percent,
                example: texts[found.other].page.url.clone(),
                other_pages: found.group - 1,
            };
            issues.add(NEAR_DUPLICATE, &text.page.url, Detail::Content(near));
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::analyze;
    use crate::checks::testing::*;
    use crate::main_text::MainText;
    use crate::model::{CrawlResult, Hreflang};

    #[test]
    fn findings() {
        let images = |images_missing_alt, image_count| {
            Detail::Content(Finding::ImagesMissingAlt {
                images_missing_alt,
                image_count,
            })
        };
        let near = |other_pages| {
            Detail::Content(Finding::NearDuplicate {
                same_percent: 97,
                example: "https://a.com/b".into(),
                other_pages,
            })
        };
        let near_json =
            |n| json!({"same_percent": 97, "example": "https://a.com/b", "other_pages": n});
        let thin = |own_words| Detail::Content(Finding::Thin { own_words });
        assert_said(&[
            (
                near(0),
                "97% the same text as https://a.com/b",
                "el 97 % del texto es el mismo que en https://a.com/b",
                near_json(0),
            ),
            (
                near(1),
                "97% the same text as https://a.com/b; 1 more page like them",
                "el 97 % del texto es el mismo que en https://a.com/b; hay otra página parecida",
                near_json(1),
            ),
            (
                near(3),
                "97% the same text as https://a.com/b; 3 more pages like them",
                "el 97 % del texto es el mismo que en https://a.com/b; hay otras 3 páginas \
                 parecidas",
                near_json(3),
            ),
            (
                thin(0),
                "no text of its own",
                "sin texto propio",
                json!({"own_words": 0}),
            ),
            (
                thin(1),
                "1 word of its own",
                "1 palabra propia",
                json!({"own_words": 1}),
            ),
            (
                thin(23),
                "23 words of its own",
                "23 palabras propias",
                json!({"own_words": 23}),
            ),
            (
                Detail::Content(Finding::Soft404 {
                    says: Some("Page not found".into()),
                    same_as: None,
                    linked_from: Some(LinkedFrom {
                        pages: 1,
                        example: "https://a.com/".into(),
                    }),
                }),
                "says “Page not found”; linked from 1 page, e.g. https://a.com/",
                "dice «Page not found»; enlazada desde 1 página: https://a.com/",
                json!({"says": "Page not found", "same_as": null,
                    "linked_from": {"pages": 1, "example": "https://a.com/"}}),
            ),
            (
                Detail::Content(Finding::Soft404 {
                    says: None,
                    same_as: Some("https://a.com/none".into()),
                    linked_from: None,
                }),
                "the same page as at an address that does not exist, https://a.com/none",
                "la misma página que en una dirección que no existe, https://a.com/none",
                json!({"says": null, "same_as": "https://a.com/none", "linked_from": null}),
            ),
            (
                images(1, 1),
                "1 of 1 image",
                "1 de 1 imagen",
                json!({"images_missing_alt": 1, "image_count": 1}),
            ),
            (
                images(2, 7),
                "2 of 7 images",
                "2 de 7 imágenes",
                json!({"images_missing_alt": 2, "image_count": 7}),
            ),
        ]);
    }
    /// A page with these blocks.
    fn page(path: &str, blocks: &[&str]) -> Page {
        let mut page = good(&format!("https://a.com{path}"));
        page.html.as_mut().unwrap().main_text = MainText::of(blocks);
        page
    }

    /// The findings of these rules, one per line.
    fn found(crawl: &CrawlResult) -> Vec<String> {
        analyze(crawl)
            .iter()
            .filter(|issue| {
                [
                    "soft-404",
                    "thin-content",
                    "duplicate-content",
                    NEAR_DUPLICATE,
                ]
                .contains(&&*issue.code)
            })
            .map(|issue| {
                format!("{} {}: {}", issue.code, issue.url, issue.detail)
                    .replace("https://a.com", "")
            })
            .collect()
    }

    /// The text of a page that only changes the city.
    fn plumber(city: &str) -> String {
        let text = words("plumbers", 120);
        format!("Plumber in {city} {text} call the best in {city} today")
    }

    #[test]
    fn pages_that_only_change_a_word() {
        let same = plumber("Lleida");
        let mut pages = vec![
            page("/", &[&words("home", 100)]),
            page("/vic", &[&plumber("Vic")]),
            page("/reus", &[&plumber("Reus")]),
            page("/lleida", &[&same]),
            page("/other", &[&words("other", 130)]),
        ];
        let expected = [
            "near-duplicate-content /lleida: 96% the same text as /reus; 1 more page like them",
            "near-duplicate-content /reus: 96% the same text as /lleida; 1 more page like them",
            "near-duplicate-content /vic: 96% the same text as /lleida; 1 more page like them",
        ];
        assert_eq!(found(&crawl(pages.clone(), vec![])), expected);
        // Whatever the order in which they came.
        pages.reverse();
        assert_eq!(found(&crawl(pages.clone(), vec![])), expected);

        let mut limited = crawl(pages.clone(), vec![]);
        limited.settings.limits.set(&NEAR_DUPLICATE_PERCENT, 99);
        assert!(found(&limited).is_empty());

        // The ones that are the same to the letter have their own rule.
        for path in ["/lleida", "/reus"] {
            let url = format!("https://a.com{path}");
            let page = pages.iter_mut().find(|page| page.url == url).unwrap();
            page.html.as_mut().unwrap().content_hash = "same".into();
        }
        assert_eq!(
            found(&crawl(pages, vec![])),
            [
                "duplicate-content /lleida: shared with 1 other page, e.g. /reus",
                "duplicate-content /reus: shared with 1 other page, e.g. /lleida",
                "near-duplicate-content /lleida: 96% the same text as /vic",
                "near-duplicate-content /vic: 96% the same text as /lleida",
            ]
        );
    }

    #[test]
    fn pages_that_are_alike_for_a_reason() {
        let pair = |paths: [&str; 2], change: fn(&mut Page)| {
            let mut pages = paths.map(|path| page(path, &[&plumber(path)]));
            pages[1].html.as_mut().unwrap().canonical = None;
            change(&mut pages[1]);
            found(&crawl(pages.to_vec(), vec![])).len()
        };
        assert_eq!(pair(["/a", "/b"], |_| {}), 2);
        assert_eq!(pair(["/a", "/a?page=2"], |_| {}), 0);
        let reasons: [fn(&mut Page); 4] = [
            |page: &mut Page| {
                page.html.as_mut().unwrap().canonical = Some("https://a.com/a".into())
            },
            |page: &mut Page| page.canonical_header = vec!["https://a.com/a".into()],
            |page: &mut Page| page.x_robots_tag = Some("noindex".into()),
            |page: &mut Page| {
                page.hreflang_header = vec![Hreflang {
                    lang: "en-US".into(),
                    href: "https://a.com/a".into(),
                }]
            },
        ];
        for reason in reasons {
            assert_eq!(pair(["/a", "/b"], reason), 0);
        }
    }

    /// `trailing-slash-duplicate` and the ones like it already tell about them.
    #[test]
    fn another_address_of_a_page_is_not_a_near_duplicate() {
        let same_heading = |paths: [&str; 2]| {
            let pages = paths.map(|path| {
                let mut page = page(path, &[&plumber(path)]);
                let html = page.html.as_mut().unwrap();
                html.title = Some("Plumbers of the whole country".into());
                html.h1 = vec!["Plumbers".into()];
                html.canonical = None;
                page
            });
            found(&crawl(pages.to_vec(), vec![])).len()
        };
        assert_eq!(same_heading(["/a", "/b"]), 2);
        assert_eq!(same_heading(["/a", "/a/"]), 0);
        assert_eq!(same_heading(["/a", "/A"]), 0);
    }

    /// A menu without its tag, on a site of short pages.
    #[test]
    fn what_most_pages_repeat_is_not_theirs() {
        let menu = words("menu", 400);
        let site = |n: usize| {
            let mut pages = vec![page("/", &[&menu, &words("home", 60)])];
            pages.extend((1..n).map(|i| {
                let path = format!("/{i}");
                page(&path, &[&menu, &words(&path, 12)])
            }));
            found(&crawl(pages, vec![]))
        };
        let thin = |i: usize| format!("thin-content /{i}: 12 words of its own");
        for n in [3, 6] {
            assert_eq!(site(n), (1..n).map(thin).collect::<Vec<_>>());
        }
        // With two pages there is no way to know what is a menu.
        assert_eq!(site(2), [""; 0]);

        // What a template repeats is not a menu if the start page lacks it.
        let mut pages = vec![page("/", &[&words("home", 60)])];
        pages.extend((1..9).map(|i| {
            let city = format!("City{i}");
            page(&format!("/{i}"), &[&city, &words("plumbers", 120)])
        }));
        assert_eq!(found(&crawl(pages, vec![])).len(), 8);
    }

    /// Each language has its own menu.
    #[test]
    fn menus_in_two_languages() {
        let mut pages = Vec::new();
        for lang in ["en", "es-ES"] {
            for i in 0..5 {
                let path = format!("/{lang}/{i}");
                let own = words(&path, if i == 0 { 60 } else { 10 });
                let mut page = page(&path, &[&words(lang, 300), &own]);
                page.depth = Some(if i == 0 { 1 } else { 2 });
                page.html.as_mut().unwrap().lang = Some(lang.into());
                pages.push(page);
            }
        }
        let found = found(&crawl(pages, vec![]));
        assert_eq!(found.len(), 8);
        assert!(
            found
                .iter()
                .all(|found| found.ends_with(": 10 words of its own"))
        );
    }

    #[test]
    fn little_text() {
        let mut hidden = page("/hidden", &["Thank you"]);
        hidden.html.as_mut().unwrap().meta_robots = Some("noindex".into());
        let mut crawl = crawl(
            vec![
                page("/", &[&words("home", 50)]),
                page("/contact", &["Write to us", "or call us"]),
                page("/empty", &[]),
                page("/blog?page=9", &["The last post"]),
                hidden,
            ],
            vec![],
        );
        assert_eq!(
            found(&crawl),
            [
                "thin-content /contact: 6 words of its own",
                "thin-content /empty: no text of its own",
            ]
        );
        crawl.settings.limits.set(&WORDS_MIN, 6);
        assert_eq!(found(&crawl), ["thin-content /empty: no text of its own"]);
        crawl.settings.limits.set(&WORDS_MIN, 0);
        assert!(found(&crawl).is_empty());
    }

    /// A page with this title, heading and text.
    fn said(path: &str, title: &str, h1: &str, text: &str) -> Page {
        let mut page = page(path, &[h1, text]);
        let html = page.html.as_mut().unwrap();
        html.title = Some(title.into());
        html.h1 = vec![h1.into()];
        html.not_found = not_found::sentence(text);
        page
    }

    #[test]
    fn pages_that_say_that_they_are_not_there() {
        let long = words("article", 150);
        let gone = "This page could not be found.";
        let found = |page: Page| found(&crawl(vec![page], vec![])).join(", ");
        for (page, says) in [
            (
                said("/x", "Page not found | Shop", "Oops", "Go home"),
                "Page not found",
            ),
            (
                said("/x", "Shop", "Página no encontrada", "Volver"),
                "Página no encontrada",
            ),
            (
                said("/x", "Shop", "404", gone),
                "This page could not be found",
            ),
            (
                said("/x", "Shop", "Oops", gone),
                "This page could not be found",
            ),
        ] {
            assert_eq!(found(page), format!("soft-404 /x: says “{says}”"));
        }
        // Articles about it, and entries of a glossary.
        for page in [
            said(
                "/x",
                "Page not found: how to fix it",
                "Page not found",
                &long,
            ),
            said(
                "/x",
                "How to fix 404 errors",
                "How to fix 404 errors",
                &long,
            ),
            said(
                "/x",
                "Error 404: qué es",
                "Error 404",
                "Lo que responde un servidor sin la página",
            ),
            said("/x", "Peugeot 404", "Peugeot 404", "A car of 1960"),
            said(
                "/x",
                "A shop",
                "A shop",
                &format!("{gone} {}", words("shop", 60)),
            ),
        ] {
            assert!(!found(page).contains("soft-404"));
        }
        // It cannot be in search results.
        let mut hidden = said("/x", "Page not found", "Page not found", gone);
        hidden.x_robots_tag = Some("noindex".into());
        assert_eq!(found(hidden), "");
    }

    #[test]
    fn pages_that_are_what_a_missing_address_gets() {
        let error = |path: &str| {
            let text = format!("Seite nicht gefunden {}", words("fehler", 40));
            said(path, "Laden", "Hoppla", &text)
        };
        let site = |errors: usize, others: usize| {
            let mut pages = vec![page("/", &[&words("home", 60)])];
            pages[0].depth = Some(0);
            pages.extend((0..errors).map(|i| error(&format!("/gone{i}"))));
            pages.extend((0..others).map(|i| {
                let path = format!("/{i}");
                page(&path, &[&words(&path, 60)])
            }));
            let mut crawl = crawl(pages, vec![]);
            crawl.missing_page = Some(error("/none"));
            found(&crawl)
        };
        let says = "the same page as at an address that does not exist, /none";
        assert_eq!(
            site(2, 4),
            [
                format!("soft-404 /gone0: {says}"),
                format!("soft-404 /gone1: {says}"),
            ]
        );
        // Most of the site is like that: it is not an error page, but what the
        // server sends before JavaScript draws it.
        assert!(site(6, 2).iter().all(|found| !found.contains("soft-404")));
        // And so it is when the start page is the same.
        let mut pages = vec![error("/")];
        pages[0].depth = Some(0);
        pages.push(error("/x"));
        pages.extend(["/1", "/2", "/3", "/4"].map(|path| page(path, &[&words(path, 60)])));
        let mut crawl = crawl(pages, vec![]);
        crawl.missing_page = Some(error("/none"));
        assert!(
            found(&crawl)
                .iter()
                .all(|found| !found.contains("soft-404"))
        );
    }
}
