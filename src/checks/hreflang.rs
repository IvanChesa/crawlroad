//! hreflang: the versions of a page in other languages, whether they are
//! named in the HTML, in the `Link` header or in a sitemap.
//!
//! A problem between two pages is told once, on the page that has to change
//! or be replaced, with how many pages name it: a single wrong page in a site
//! with twenty languages is one finding, not twenty. And an address that the
//! crawl did not visit is not judged.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::{Family, Issues, Need, Severity, Site, rule};
use crate::detail::{Answer, Detail, LinkedFrom, Part};
use crate::explanations::{Lang, hreflang as texts};
use crate::model::{HreflangSource, Page};
use crate::saved::present;
use crate::sitemap::MAX_FILES;

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule(
            "hreflang-invalid-code",
            Severity::Error,
            &texts::INVALID_CODE,
            &[Need::Sitemaps],
        ),
        rule(
            "hreflang-broken-target",
            Severity::Error,
            &texts::BROKEN_TARGET,
            &[Need::WholeSite, Need::Sitemaps],
        ),
        rule(
            "hreflang-missing-return",
            Severity::Error,
            &texts::MISSING_RETURN,
            &[Need::WholeSite, Need::Sitemaps],
        ),
        rule(
            "hreflang-canonicalised",
            Severity::Error,
            &texts::CANONICALISED,
            &[Need::WholeSite, Need::Sitemaps],
        ),
        rule(
            "hreflang-missing-self",
            Severity::Warning,
            &texts::MISSING_SELF,
            &[Need::Sitemaps],
        ),
        rule(
            "hreflang-missing-x-default",
            Severity::Notice,
            &texts::MISSING_X_DEFAULT,
            &[Need::Sitemaps],
        ),
    ],
    limits: &[],
    check,
};

const X_DEFAULT: &str = "x-default";

/// Codes that a phrase names. The data has them all.
const CODES_SAID: usize = 5;

/// Redirects followed to know which page an address stands for.
const MAX_HOPS: usize = 10;

/// ISO 639-1: every language with a code of two letters. Withdrawn codes, such
/// as `iw` or `in`, are not here.
const LANGUAGES: &str = "\
    aa ab ae af ak am an ar as av ay az ba be bg bi bm bn bo br bs ca ce ch co cr cs cu cv cy \
    da de dv dz ee el en eo es et eu fa ff fi fj fo fr fy ga gd gl gn gu gv ha he hi ho hr ht \
    hu hy hz ia id ie ig ii ik io is it iu ja jv ka kg ki kj kk kl km kn ko kr ks ku kv kw ky \
    la lb lg li ln lo lt lu lv mg mh mi mk ml mn mr ms mt my na nb nd ne ng nl nn no nr nv ny \
    oc oj om or os pa pi pl ps pt qu rm rn ro ru rw sa sc sd se sg si sk sl sm sn so sq sr ss \
    st su sv sw ta te tg th ti tk tl tn to tr ts tt tw ty ug uk ur uz ve vi vo wa wo xh yi yo \
    za zh zu";

/// ISO 3166-1 alpha-2: the assigned codes. Reserved ones, such as `UK` or `EU`,
/// are not here.
const REGIONS: &str = "\
    AD AE AF AG AI AL AM AO AQ AR AS AT AU AW AX AZ BA BB BD BE BF BG BH BI BJ BL BM BN BO BQ \
    BR BS BT BV BW BY BZ CA CC CD CF CG CH CI CK CL CM CN CO CR CU CV CW CX CY CZ DE DJ DK DM \
    DO DZ EC EE EG EH ER ES ET FI FJ FK FM FO FR GA GB GD GE GF GG GH GI GL GM GN GP GQ GR GS \
    GT GU GW GY HK HM HN HR HT HU ID IE IL IM IN IO IQ IR IS IT JE JM JO JP KE KG KH KI KM KN \
    KP KR KW KY KZ LA LB LC LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK ML MM MN MO MP MQ \
    MR MS MT MU MV MW MX MY MZ NA NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG PH PK PL PM \
    PN PR PS PT PW PY QA RE RO RS RU RW SA SB SC SD SE SG SH SI SJ SK SL SM SN SO SR SS ST SV \
    SX SY SZ TC TD TF TG TH TJ TK TL TM TN TO TR TT TV TW TZ UA UG UM US UY UZ VA VC VE VG VI \
    VN VU WF WS YE YT ZA ZM ZW";

/// What is wrong with a code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CodeProblem {
    /// It is not written as `es` or `es-MX`.
    Format,
    Language,
    Region,
}

impl CodeProblem {
    /// A script between both, as in `zh-Hant-TW`, is accepted without checking
    /// which one it is.
    fn of(code: &str) -> Option<Self> {
        if code.eq_ignore_ascii_case(X_DEFAULT) {
            return None;
        }
        let known = |list: &str, code: &str| {
            list.split_ascii_whitespace()
                .any(|known| known.eq_ignore_ascii_case(code))
        };
        let parts: Vec<&str> = code.split('-').collect();
        let written = |part: &&str| {
            (2..=8).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_alphanumeric())
        };
        let is_script =
            |part: &str| part.len() == 4 && part.bytes().all(|b| b.is_ascii_alphabetic());
        let region = match parts[1..] {
            _ if !parts.iter().all(written) => return Some(CodeProblem::Format),
            [] => None,
            [script] if is_script(script) => None,
            [region] => Some(region),
            [script, region] if is_script(script) => Some(region),
            _ => return Some(CodeProblem::Format),
        };
        if !known(LANGUAGES, parts[0]) {
            Some(CodeProblem::Language)
        } else if region.is_some_and(|region| !known(REGIONS, region)) {
            Some(CodeProblem::Region)
        } else {
            None
        }
    }

    fn say(self, lang: Lang) -> &'static str {
        match (lang, self) {
            (Lang::En, CodeProblem::Format) => "wrong format",
            (Lang::En, CodeProblem::Language) => "unknown language",
            (Lang::En, CodeProblem::Region) => "unknown region",
            (Lang::Es, CodeProblem::Format) => "mal escrito",
            (Lang::Es, CodeProblem::Language) => "idioma desconocido",
            (Lang::Es, CodeProblem::Region) => "región desconocida",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InvalidCode {
    pub code: String,
    pub problem: CodeProblem,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Finding {
    Codes {
        invalid_codes: Vec<InvalidCode>,
    },
    /// An alternate that search engines cannot show.
    Target {
        #[serde(flatten)]
        answer: Answer,
        #[serde(deserialize_with = "present")]
        redirect_to: Option<String>,
        noindex: bool,
        /// The pages that name it.
        alternate_of: LinkedFrom,
    },
    MissingReturn {
        missing_return_to: LinkedFrom,
    },
    Canonicalised {
        canonical: String,
        /// `None` when only the page itself does.
        #[serde(deserialize_with = "present")]
        alternate_of: Option<LinkedFrom>,
    },
}

/// What goes before the example in "alternate of 3 pages, e.g. …".
fn alternate_of(pages: usize, lang: Lang) -> String {
    match (lang, pages) {
        (Lang::En, 1) => "alternate of 1 page, e.g. ".into(),
        (Lang::En, n) => format!("alternate of {n} pages, e.g. "),
        (Lang::Es, 1) => "alternativa de 1 página: ".into(),
        (Lang::Es, n) => format!("alternativa de {} páginas, por ejemplo ", lang.number(n)),
    }
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        let text = |text: &str| Part::Text(text.into());
        match self {
            Finding::Codes { invalid_codes } => {
                let mut parts = Vec::new();
                for (i, InvalidCode { code, problem }) in
                    invalid_codes.iter().take(CODES_SAID).enumerate()
                {
                    parts.push(text(if i > 0 { ", \"" } else { "\"" }));
                    parts.push(Part::Quote(code));
                    parts.push(Part::Text(format!("\" ({})", problem.say(lang))));
                }
                let more = invalid_codes.len().saturating_sub(CODES_SAID);
                if more > 0 {
                    parts.push(Part::Text(match lang {
                        Lang::En => format!(" and {more} more"),
                        Lang::Es => format!(" y {} más", lang.number(more)),
                    }));
                }
                parts
            }
            Finding::Target {
                answer,
                redirect_to,
                noindex,
                alternate_of: from,
            } => {
                let mut parts = match (redirect_to, lang) {
                    (Some(target), Lang::En) => vec![
                        Part::Text(format!("{} to ", answer.say(lang))),
                        Part::Url(target),
                    ],
                    (Some(target), Lang::Es) => {
                        let status = answer.status.unwrap_or_default();
                        vec![
                            Part::Text(format!("redirige ({status}) a ")),
                            Part::Url(target),
                        ]
                    }
                    (None, _) if *noindex => vec![text("noindex")],
                    (None, _) => vec![Part::Text(answer.say(lang))],
                };
                parts.push(Part::Text(format!("; {}", alternate_of(from.pages, lang))));
                parts.push(Part::Url(&from.example));
                parts
            }
            Finding::MissingReturn { missing_return_to } => {
                let said = match (lang, missing_return_to.pages) {
                    (Lang::En, 1) => "does not name 1 page that names it, e.g. ".into(),
                    (Lang::En, n) => format!("does not name {n} pages that name it, e.g. "),
                    (Lang::Es, 1) => "no indica 1 página que sí la indica: ".into(),
                    (Lang::Es, n) => format!(
                        "no indica {} páginas que sí la indican, por ejemplo ",
                        lang.number(n)
                    ),
                };
                vec![Part::Text(said), Part::Url(&missing_return_to.example)]
            }
            Finding::Canonicalised {
                canonical,
                alternate_of: from,
            } => {
                let mut parts = vec![
                    text(match lang {
                        Lang::En => "canonical is ",
                        Lang::Es => "su canonical es ",
                    }),
                    Part::Url(canonical),
                ];
                if let Some(from) = from {
                    parts.push(Part::Text(format!("; {}", alternate_of(from.pages, lang))));
                    parts.push(Part::Url(&from.example));
                }
                parts
            }
        }
    }
}

/// An address that some pages name as their version in another language.
#[derive(Default)]
struct Named<'a> {
    /// The other pages that name it, and whether only a sitemap says so.
    by: Vec<(&'a str, bool)>,
    /// The codes they give it.
    codes: HashSet<&'a str>,
}

/// The pages among `urls`; `None` when there are none.
fn pages(urls: &[&str]) -> Option<LinkedFrom> {
    urls.first().map(|first| LinkedFrom {
        pages: urls.len(),
        example: first.to_string(),
    })
}

/// Where `url` ends after its redirects.
fn redirected<'a>(site: &Site<'a>, mut url: &'a str) -> &'a str {
    for _ in 0..MAX_HOPS {
        match site.by_url.get(url) {
            Some(page) if page.is_redirect() => {
                url = page.redirect_to.as_deref().unwrap_or(url);
            }
            _ => break,
        }
    }
    url
}

/// The page that `url` stands for: where its redirects end and, if that page
/// has a canonical, that one. A link to an old address of a page is still a
/// link to that page: what is wrong there is the old address, and it is told on
/// its own.
fn settled<'a>(site: &Site<'a>, url: &'a str) -> &'a str {
    let url = redirected(site, url);
    let page = site.by_url.get(url).copied();
    match page.and_then(Page::canonical) {
        Some(canonical) => redirected(site, canonical),
        None => url,
    }
}

/// Whether `page` was read to its end: what it does not say is known.
fn was_read(page: &Page) -> bool {
    page.internal && page.status == Some(200) && page.error.is_none()
}

/// `es` in `es-MX`.
fn language(code: &str) -> String {
    let language = code.split('-').next().unwrap_or_default();
    language.to_ascii_lowercase()
}

fn check(site: &Site, issues: &mut Issues) {
    let mut named: HashMap<&str, Named> = HashMap::new();

    // Only what an indexable page says counts. The others are not in search
    // results, and a copy with a canonical repeats what the main page says.
    for page in site.crawl.pages.iter() {
        if !was_read(page) || !page.indexability().0 || page.hreflang().next().is_none() {
            continue;
        }
        let url = page.url.as_str();
        let mut invalid_codes: Vec<InvalidCode> = Vec::new();
        let mut codes_seen: HashSet<&str> = HashSet::new();
        let (mut names_itself, mut names_others, mut has_x_default) = (false, false, false);
        // Each address once, and whether only a sitemap has it.
        let mut addresses: HashMap<&str, bool> = HashMap::new();
        for (source, found) in page.hreflang() {
            let href = found.href.as_str();
            has_x_default |= found.lang.eq_ignore_ascii_case(X_DEFAULT);
            let itself = settled(site, href) == url;
            names_itself |= itself;
            names_others |= !itself;
            *addresses.entry(href).or_insert(true) &= source == HreflangSource::Sitemap;
            let codes = &mut named.entry(href).or_default().codes;
            codes.insert(&found.lang);
            if codes_seen.insert(&found.lang)
                && let Some(problem) = CodeProblem::of(&found.lang)
            {
                let code = found.lang.clone();
                invalid_codes.push(InvalidCode { code, problem });
            }
        }
        for (href, only_in_sitemap) in addresses.into_iter().filter(|(href, _)| *href != url) {
            let named = named.get_mut(href).expect("it was just added");
            named.by.push((url, only_in_sitemap));
        }

        if !invalid_codes.is_empty() {
            let codes = Finding::Codes { invalid_codes };
            issues.add("hreflang-invalid-code", url, Detail::Hreflang(codes));
        }
        if !names_itself {
            issues.add("hreflang-missing-self", url, Detail::None);
        }
        if names_others && !has_x_default {
            issues.add("hreflang-missing-x-default", url, Detail::None);
        }
    }

    for page in &site.crawl.pages {
        let url = page.url.as_str();
        let named_here = named.get(url);
        let by: Vec<&str> = named_here
            .iter()
            .flat_map(|named| &named.by)
            .map(|(from, _)| *from)
            .collect();
        match (page.indexability().1, page.canonical()) {
            // A canonical that comes back to the page through a redirect is
            // wrong, but it does not name another page.
            ("canonicalised", Some(canonical)) if redirected(site, canonical) != url => {
                let itself = page.hreflang().any(|(_, found)| found.href == url);
                if (itself || !by.is_empty()) && !same_language(page, canonical, &named) {
                    let finding = Finding::Canonicalised {
                        canonical: canonical.into(),
                        alternate_of: pages(&by),
                    };
                    issues.add("hreflang-canonicalised", url, Detail::Hreflang(finding));
                }
            }
            // What it says is not known, and it has its own rule.
            ("canonicalised" | "unreadable answer", _) => {}
            // It answers, and `meta-refresh` says what is wrong with it.
            ("meta refresh", _) => {}
            ("", _) => {
                let missing = missing_return(site, page, named_here);
                if let Some(missing_return_to) = pages(&missing) {
                    let finding = Finding::MissingReturn { missing_return_to };
                    issues.add("hreflang-missing-return", url, Detail::Hreflang(finding));
                }
            }
            _ => {
                if let Some(alternate_of) = pages(&by)
                    && !named_here.is_some_and(|named| sends_people_on(page, &named.codes))
                {
                    let finding = Finding::Target {
                        answer: Answer::of(page),
                        redirect_to: page.redirect_to.clone(),
                        noindex: page.status == Some(200) && page.noindex(),
                        alternate_of,
                    };
                    issues.add("hreflang-broken-target", url, Detail::Hreflang(finding));
                }
            }
        }
    }
}

/// The pages that name `page` and that it does not name.
fn missing_return<'a>(site: &Site<'a>, page: &'a Page, named: Option<&Named<'a>>) -> Vec<&'a str> {
    let Some(named) = named.filter(|_| was_read(page)) else {
        return Vec::new();
    };
    // When a sitemap is missing, the return may be in it.
    let sitemaps = &site.crawl.sitemaps;
    let all_sitemaps_read =
        sitemaps.len() < MAX_FILES && sitemaps.iter().all(|file| file.status == Some(200));
    let returns: HashSet<&str> = page
        .hreflang()
        .map(|(_, found)| settled(site, &found.href))
        .collect();
    named
        .by
        .iter()
        .filter(|(from, only_in_sitemap)| {
            !returns.contains(from) && (all_sitemaps_read || !only_in_sitemap)
        })
        .map(|(from, _)| *from)
        .collect()
}

/// Whether `page` and its canonical are for people who speak the same
/// language: `de-AT` and `de-DE`. For those, Google recommends a canonical and
/// hreflang at the same time.
fn same_language(page: &Page, canonical: &str, named: &HashMap<&str, Named>) -> bool {
    let languages = |url: &str| -> HashSet<String> {
        let own = page.hreflang().filter(|(_, found)| found.href == url);
        named
            .get(url)
            .iter()
            .flat_map(|named| named.codes.iter().copied())
            .chain(own.map(|(_, found)| found.lang.as_str()))
            .filter(|code| !code.eq_ignore_ascii_case(X_DEFAULT))
            .map(language)
            .collect()
    };
    !languages(&page.url).is_disjoint(&languages(canonical))
}

/// Whether `page` is there to send each visitor to their language: only
/// `x-default`, and with a temporary redirect. That is one of its uses.
fn sends_people_on(page: &Page, codes: &HashSet<&str>) -> bool {
    page.is_redirect()
        && matches!(page.status, Some(302 | 303 | 307))
        && codes
            .iter()
            .all(|code| code.eq_ignore_ascii_case(X_DEFAULT))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::analyze;
    use crate::checks::testing::*;
    use crate::checks::{Issue, RULES};
    use crate::model::Hreflang;

    const EN: &str = "https://a.com/en";
    const ES: &str = "https://a.com/es";
    const DE: &str = "https://a.com/de";
    const HOME: &str = "https://a.com/";
    /// A set with nothing to say about it.
    const ALL: &[(&str, &str)] = &[("en", EN), ("es", ES), ("x-default", EN)];

    fn annotations(found: &[(&str, &str)]) -> Vec<Hreflang> {
        let annotation = |(lang, href): &(&str, &str)| Hreflang {
            lang: lang.to_string(),
            href: href.to_string(),
        };
        found.iter().map(annotation).collect()
    }

    fn page(url: &str, found: &[(&str, &str)]) -> Page {
        let mut page = good(url);
        page.html.as_mut().unwrap().hreflang = annotations(found);
        page
    }

    fn canonical(mut page: Page, url: &str) -> Page {
        page.html.as_mut().unwrap().canonical = Some(url.into());
        page
    }

    /// What this family finds: the rule, the URL and the detail.
    fn found(pages: Vec<Page>) -> Vec<(String, String, String)> {
        ours(analyze(&crawl(pages, vec![])))
    }

    fn ours(issues: Vec<Issue>) -> Vec<(String, String, String)> {
        issues
            .into_iter()
            .filter_map(|i| Some((i.code.strip_prefix("hreflang-")?.into(), i.url, i.detail)))
            .collect()
    }

    fn one(code: &str, url: &str, detail: &str) -> Vec<(String, String, String)> {
        vec![(code.into(), url.into(), detail.into())]
    }

    #[test]
    fn findings() {
        let from = |pages| LinkedFrom {
            pages,
            example: EN.into(),
        };
        let target = |status, blocked_by_robots, redirect_to: Option<&str>, noindex, pages| {
            Detail::Hreflang(Finding::Target {
                answer: Answer {
                    status,
                    error: None,
                    blocked_by_robots,
                },
                redirect_to: redirect_to.map(String::from),
                noindex,
                alternate_of: from(pages),
            })
        };
        let json = |status: Option<u16>, blocked: bool, to: Option<&str>, noindex: bool, n| {
            json!({
                "status": status, "error": null, "blocked_by_robots": blocked,
                "redirect_to": to, "noindex": noindex,
                "alternate_of": {"pages": n, "example": EN},
            })
        };
        let codes = |codes: &[(&str, CodeProblem)]| {
            let invalid = |(code, problem): &(&str, CodeProblem)| InvalidCode {
                code: code.to_string(),
                problem: *problem,
            };
            Detail::Hreflang(Finding::Codes {
                invalid_codes: codes.iter().map(invalid).collect(),
            })
        };
        let many = [("xx", CodeProblem::Language); 7];
        assert_said(&[
            (
                codes(&[
                    ("en-UK", CodeProblem::Region),
                    ("es_ES", CodeProblem::Format),
                ]),
                "\"en-UK\" (unknown region), \"es_ES\" (wrong format)",
                "\"en-UK\" (región desconocida), \"es_ES\" (mal escrito)",
                json!({"invalid_codes": [
                    {"code": "en-UK", "problem": "region"},
                    {"code": "es_ES", "problem": "format"},
                ]}),
            ),
            (
                codes(&many),
                "\"xx\" (unknown language), \"xx\" (unknown language), \"xx\" (unknown language), \
                 \"xx\" (unknown language), \"xx\" (unknown language) and 2 more",
                "\"xx\" (idioma desconocido), \"xx\" (idioma desconocido), \
                 \"xx\" (idioma desconocido), \"xx\" (idioma desconocido), \
                 \"xx\" (idioma desconocido) y 2 más",
                json!({"invalid_codes": vec![json!({"code": "xx", "problem": "language"}); 7]}),
            ),
            (
                target(Some(404), false, None, false, 3),
                "404; alternate of 3 pages, e.g. https://a.com/en",
                "responde 404; alternativa de 3 páginas, por ejemplo https://a.com/en",
                json(Some(404), false, None, false, 3),
            ),
            (
                target(Some(301), false, Some(DE), false, 1),
                "301 to https://a.com/de; alternate of 1 page, e.g. https://a.com/en",
                "redirige (301) a https://a.com/de; alternativa de 1 página: https://a.com/en",
                json(Some(301), false, Some(DE), false, 1),
            ),
            (
                target(Some(200), false, None, true, 12_000),
                "noindex; alternate of 12000 pages, e.g. https://a.com/en",
                "noindex; alternativa de 12.000 páginas, por ejemplo https://a.com/en",
                json(Some(200), false, None, true, 12_000),
            ),
            (
                target(None, true, None, false, 1),
                "blocked by robots.txt; alternate of 1 page, e.g. https://a.com/en",
                "bloqueada por robots.txt; alternativa de 1 página: https://a.com/en",
                json(None, true, None, false, 1),
            ),
            (
                Detail::Hreflang(Finding::MissingReturn {
                    missing_return_to: from(1),
                }),
                "does not name 1 page that names it, e.g. https://a.com/en",
                "no indica 1 página que sí la indica: https://a.com/en",
                json!({"missing_return_to": {"pages": 1, "example": EN}}),
            ),
            (
                Detail::Hreflang(Finding::MissingReturn {
                    missing_return_to: from(2),
                }),
                "does not name 2 pages that name it, e.g. https://a.com/en",
                "no indica 2 páginas que sí la indican, por ejemplo https://a.com/en",
                json!({"missing_return_to": {"pages": 2, "example": EN}}),
            ),
            (
                Detail::Hreflang(Finding::Canonicalised {
                    canonical: DE.into(),
                    alternate_of: Some(from(2)),
                }),
                "canonical is https://a.com/de; alternate of 2 pages, e.g. https://a.com/en",
                "su canonical es https://a.com/de; alternativa de 2 páginas, \
                 por ejemplo https://a.com/en",
                json!({"canonical": DE, "alternate_of": {"pages": 2, "example": EN}}),
            ),
            (
                Detail::Hreflang(Finding::Canonicalised {
                    canonical: DE.into(),
                    alternate_of: None,
                }),
                "canonical is https://a.com/de",
                "su canonical es https://a.com/de",
                json!({"canonical": DE, "alternate_of": null}),
            ),
        ]);
    }

    #[test]
    fn codes() {
        for good in [
            "es",
            "ES",
            "es-MX",
            "en-gb",
            "zh-Hant",
            "zh-Hant-TW",
            "zh-TW",
            "x-default",
            "X-Default",
            "be",
            "uk",
        ] {
            assert_eq!(CodeProblem::of(good), None, "{good}");
        }
        for (bad, problem) in [
            ("", CodeProblem::Format),
            ("es_ES", CodeProblem::Format),
            ("es-", CodeProblem::Format),
            ("en, es", CodeProblem::Format),
            ("en-GB-US", CodeProblem::Format),
            ("españa", CodeProblem::Format),
            ("default", CodeProblem::Language),
            ("GB", CodeProblem::Language),
            ("eng", CodeProblem::Language),
            ("spanish", CodeProblem::Language),
            ("iw", CodeProblem::Language),
            ("xx-ES", CodeProblem::Language),
            // The ones Google names: reserved, and not a country.
            ("en-UK", CodeProblem::Region),
            ("en-EU", CodeProblem::Region),
            ("en-UN", CodeProblem::Region),
            ("es-419", CodeProblem::Region),
            ("zh-Hant-XX", CodeProblem::Region),
        ] {
            assert_eq!(CodeProblem::of(bad), Some(problem), "{bad}");
        }
        assert_eq!(LANGUAGES.split_whitespace().count(), 183);
        assert_eq!(REGIONS.split_whitespace().count(), 249);
    }

    #[test]
    fn a_site_without_hreflang_hears_nothing() {
        let copy = canonical(good(ES), EN);
        let pages = vec![good(EN), copy, status(DE, 404), redirect(HOME, EN)];
        assert_eq!(found(pages), vec![]);
    }

    /// The three sources are worth the same, and complete each other.
    #[test]
    fn a_complete_set_hears_nothing() {
        let mut header = good(ES);
        header.html = None;
        header.hreflang_header = annotations(ALL);
        assert_eq!(found(vec![page(EN, ALL), header]), vec![]);

        let mut sitemap = good(ES);
        sitemap.hreflang_sitemap = annotations(ALL);
        assert_eq!(found(vec![page(EN, ALL), sitemap]), vec![]);

        let mut mixed = page(ES, &ALL[..1]);
        mixed.hreflang_header = annotations(&ALL[1..2]);
        mixed.hreflang_sitemap = annotations(&ALL[2..]);
        assert_eq!(found(vec![page(EN, ALL), mixed]), vec![]);
    }

    #[test]
    fn wrong_codes_are_told_once_for_each_page() {
        let set = [
            ("en-UK", EN),
            ("en-UK", ES),
            ("es_ES", ES),
            ("x-default", EN),
        ];
        assert_eq!(
            found(vec![page(EN, &set), page(ES, ALL)]),
            one(
                "invalid-code",
                EN,
                "\"en-UK\" (unknown region), \"es_ES\" (wrong format)"
            )
        );
    }

    #[test]
    fn a_page_has_to_name_itself() {
        let others = [("es", ES), ("x-default", ES)];
        assert_eq!(
            found(vec![page(EN, &others), page(ES, ALL)]),
            one("missing-self", EN, "")
        );
        // With an old address it does: the old address is the problem.
        let old = "http://a.com/en";
        let set = [("en", old), ("es", ES), ("x-default", ES)];
        assert_eq!(
            found(vec![page(EN, &set), page(ES, ALL), redirect(old, EN)]),
            one(
                "broken-target",
                old,
                "301 to https://a.com/en; alternate of 1 page, e.g. https://a.com/en"
            )
        );
    }

    #[test]
    fn a_set_without_x_default() {
        let issues = found(vec![page(EN, &ALL[..2]), page(ES, ALL)]);
        assert_eq!(issues, one("missing-x-default", EN, ""));
        // With no other version there is nobody to choose for.
        assert_eq!(found(vec![page(EN, &ALL[..1])]), vec![]);
    }

    /// One page that does not answer to its set is one finding.
    #[test]
    fn missing_returns_are_told_on_the_page_that_lacks_them() {
        let set = [("en", EN), ("es", ES), ("de", DE), ("x-default", EN)];
        assert_eq!(
            found(vec![page(EN, &set), page(ES, &set), good(DE)]),
            one(
                "missing-return",
                DE,
                "does not name 2 pages that name it, e.g. https://a.com/en"
            )
        );
        // The one that names them all but one.
        let short = [("de", DE), ("es", ES), ("x-default", ES)];
        assert_eq!(
            found(vec![page(EN, &set), page(ES, &set), page(DE, &short)]),
            one(
                "missing-return",
                DE,
                "does not name 1 page that names it, e.g. https://a.com/en"
            )
        );
    }

    #[test]
    fn alternates_that_cannot_be_shown() {
        let set = [("en", EN), ("es", ES), ("de", DE), ("x-default", EN)];
        let with = |target: Page| found(vec![page(EN, &set), page(ES, &set), target]);
        let of = "alternate of 2 pages, e.g. https://a.com/en";

        let gone = with(status(DE, 404));
        assert_eq!(gone, one("broken-target", DE, &format!("404; {of}")));
        let moved = with(redirect(DE, HOME));
        let said = format!("301 to https://a.com/; {of}");
        assert_eq!(moved, one("broken-target", DE, &said));

        // Its own annotations do not matter: nobody will see that page.
        let mut hidden = page(DE, &[("en-UK", EN)]);
        hidden.html.as_mut().unwrap().meta_robots = Some("noindex".into());
        let hidden = with(hidden);
        assert_eq!(hidden, one("broken-target", DE, &format!("noindex; {of}")));

        let blocked = with(Page {
            url: DE.into(),
            internal: true,
            blocked_by_robots: true,
            ..Page::default()
        });
        let said = format!("blocked by robots.txt; {of}");
        assert_eq!(blocked, one("broken-target", DE, &said));

        // On another site, all there is to judge is the answer.
        let external = |status| Page {
            internal: false,
            status: Some(status),
            ..status_only(DE)
        };
        assert_eq!(with(external(200)), vec![]);
        assert_eq!(
            with(external(404)),
            one("broken-target", DE, &format!("404; {of}"))
        );
    }

    fn status_only(url: &str) -> Page {
        Page {
            depth: None,
            ..status(url, 200)
        }
    }

    #[test]
    fn what_was_not_crawled_is_not_judged() {
        let set = [
            ("en", EN),
            ("es", "https://other.com/es"),
            ("de", DE),
            ("x-default", EN),
        ];
        assert_eq!(found(vec![page(EN, &set)]), vec![]);

        // A page that broke off may have had the rest.
        let mut half = good(DE);
        half.error = Some("bad response body".into());
        assert_eq!(found(vec![page(EN, &set), half]), vec![]);

        // And so may a sitemap that could not be read.
        let mut listed = good(EN);
        listed.hreflang_sitemap = annotations(ALL);
        let mut crawl = crawl(vec![listed, good(ES)], vec![]);
        assert_eq!(ours(analyze(&crawl)).len(), 1);
        let mut failed = crawl.sitemaps[0].clone();
        failed.status = Some(500);
        crawl.sitemaps.push(failed);
        assert_eq!(ours(analyze(&crawl)), vec![]);
    }

    /// `x-default` can be the address that sends people to their language.
    #[test]
    fn x_default_can_redirect() {
        let set = [("en", EN), ("es", ES), ("x-default", HOME)];
        let with = |home: Page| found(vec![page(EN, &set), page(ES, &set), home]);
        let chooses = Page {
            status: Some(302),
            ..redirect(HOME, EN)
        };
        assert_eq!(with(chooses), vec![]);
        assert_eq!(with(redirect(HOME, EN))[0].0, "broken-target");
        assert_eq!(with(status(HOME, 404))[0].0, "broken-target");
    }

    #[test]
    fn an_alternate_with_its_canonical_elsewhere() {
        let copy = canonical(page(ES, ALL), EN);
        assert_eq!(
            found(vec![page(EN, ALL), copy.clone()]),
            one(
                "canonicalised",
                ES,
                "canonical is https://a.com/en; alternate of 1 page, e.g. https://a.com/en"
            )
        );
        // Also when only the page itself says it is an alternate.
        assert_eq!(
            found(vec![good(EN), copy]),
            one("canonicalised", ES, "canonical is https://a.com/en")
        );
    }

    #[test]
    fn canonicals_that_do_not_clash() {
        // The same language in two countries.
        let (at, de) = ("https://a.com/at", "https://a.com/de");
        let set = [("de-DE", de), ("de-AT", at), ("x-default", de)];
        let austria = canonical(page(at, &set), de);
        assert_eq!(found(vec![page(de, &set), austria]), vec![]);

        // A copy of a page, with the set of the page. Nobody says that the
        // copy is an alternate.
        let copy = canonical(page("https://a.com/en?ref=mail", ALL), EN);
        assert_eq!(found(vec![page(EN, ALL), page(ES, ALL), copy]), vec![]);

        // A canonical with the old address of the page itself.
        let old = "http://a.com/es";
        let itself = canonical(page(ES, ALL), old);
        assert_eq!(
            found(vec![page(EN, ALL), itself, redirect(old, ES)]),
            vec![]
        );
    }

    #[test]
    fn the_family_is_in_the_list() {
        let ours = RULES.iter().filter(|r| r.code.starts_with("hreflang-"));
        assert_eq!(ours.count(), FAMILY.rules.len());
    }
}
