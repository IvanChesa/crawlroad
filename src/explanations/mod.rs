//! What each rule means, why it matters and how to fix it: the texts behind
//! `crawlroad explain` and the reports.
//!
//! There is one file for each family of rules in `src/checks/`, with the
//! texts of each rule in every language, one next to the other. To add a
//! language: a variant in [`Lang`], its entry in [`Lang::ALL`] and a field in
//! [`Texts`]. The compiler asks for the rest: the titles and texts of every
//! rule, the phrases of the findings (`src/checks/` and [`crate::detail`]), the
//! summary on screen and the words of the HTML report.
//!
//! The Spanish is that of Spain, with the words people who do SEO use there:
//! title, meta description, canonical, noindex, sitemap. «URL» does not change
//! in the plural.
//!
//! Only what people read changes with the language. The CSV files and
//! `crawl.json` are data, and are the same in all of them.

use std::borrow::Cow;

use crate::checks::Rule;
use crate::limits::Limits;

pub(crate) mod addresses;
pub(crate) mod content;
pub(crate) mod hreflang;
pub(crate) mod indexing;
pub(crate) mod links;
pub(crate) mod metadata;
pub(crate) mod redirects;
pub(crate) mod resources;
pub(crate) mod responses;
pub(crate) mod sitemaps;
pub(crate) mod structured_data;

/// What is written about a rule.
#[derive(Debug)]
pub struct Texts {
    pub en: Text,
    pub es: Text,
}

/// What is written about a rule in one language.
///
/// It is plain text, except that code (tags, URLs, headers) goes between
/// backticks, so that a report can style it. `{name}` stands for the value of
/// the limit with that name: `{title_max}`.
#[derive(Debug)]
pub struct Text {
    pub title: &'static str,
    /// What the crawler found.
    pub meaning: &'static str,
    /// What it does to visitors and search engines.
    pub why: &'static str,
    /// What to do about it.
    pub fix: &'static str,
}

/// The three texts of a rule, ready to be read. See [`Text`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explanation {
    pub meaning: Cow<'static, str>,
    pub why: Cow<'static, str>,
    pub fix: Cow<'static, str>,
}

/// A language that people can read the results in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    En,
    Es,
}

impl Lang {
    pub const ALL: &'static [Lang] = &[Lang::En, Lang::Es];

    /// Its language tag: `en`.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        Lang::ALL.iter().copied().find(|lang| lang.code() == code)
    }

    /// A whole number as it is written in this language. English does without
    /// separators: that is how `issues.csv` has always had them.
    pub(crate) fn number(self, n: impl TryInto<u64>) -> String {
        let digits = n.try_into().unwrap_or(u64::MAX).to_string();
        match self {
            // Spanish groups the digits from five on: 1234, 12.345.
            Lang::Es if digits.len() > 4 => {
                let mut grouped = String::new();
                for (i, digit) in digits.chars().enumerate() {
                    if i > 0 && (digits.len() - i).is_multiple_of(3) {
                        grouped.push('.');
                    }
                    grouped.push(digit);
                }
                grouped
            }
            _ => digits,
        }
    }

    /// `n` of each hundred: "90%".
    pub(crate) fn percent(self, n: u64) -> String {
        match self {
            Lang::En => format!("{n}%"),
            Lang::Es => format!("{n} %"),
        }
    }

    /// `number`, already written with a decimal point, as it is written in
    /// this language.
    pub(crate) fn decimal(self, number: String) -> String {
        match self {
            Lang::En => number,
            Lang::Es => number.replace('.', ","),
        }
    }
}

impl Rule {
    fn text(&self, lang: Lang) -> &'static Text {
        match lang {
            Lang::En => &self.texts.en,
            Lang::Es => &self.texts.es,
        }
    }
}

/// The title of `rule` in `lang`, with the `limits` of a crawl.
pub fn title_for(rule: &Rule, lang: Lang, limits: &Limits) -> Cow<'static, str> {
    limits.fill(rule.text(lang).title, lang)
}

/// The explanation of `rule` in `lang`, with the `limits` of a crawl.
pub fn explanation_for(rule: &Rule, lang: Lang, limits: &Limits) -> Explanation {
    let text = rule.text(lang);
    Explanation {
        meaning: limits.fill(text.meaning, lang),
        why: limits.fill(text.why, lang),
        fix: limits.fill(text.fix, lang),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::metadata::{DESCRIPTION_MIN, TITLE_MAX};
    use crate::checks::responses::SLOW_MS;
    use crate::checks::{RULES, limits, rule_for};

    #[test]
    fn every_rule_has_its_texts() {
        for &lang in Lang::ALL {
            for rule in RULES.iter() {
                let text = rule.text(lang);
                for (name, text) in [
                    ("title", text.title),
                    ("meaning", text.meaning),
                    ("why", text.why),
                    ("fix", text.fix),
                ] {
                    let place = format!("{} / {name} / {lang:?}", rule.code);
                    assert!(!text.trim().is_empty(), "{place}: empty");
                    assert!(
                        name == "title" || text.ends_with('.'),
                        "{place}: not a full sentence"
                    );
                    // A slip in a string that spans several lines.
                    assert!(!text.contains("  "), "{place}: double space");
                    assert!(!text.contains('\n'), "{place}: line break");
                    assert!(
                        text.matches('`').count().is_multiple_of(2),
                        "{place}: backtick without its pair"
                    );
                }
            }
        }
    }

    /// The names between braces in the texts of a rule.
    fn marks(text: &Text) -> Vec<&'static str> {
        let mut marks: Vec<_> = [text.title, text.meaning, text.why, text.fix]
            .into_iter()
            .flat_map(|text| text.split('{').skip(1))
            .filter_map(|rest| rest.split_once('}'))
            .map(|(name, _)| name)
            .collect();
        marks.sort_unstable();
        marks.dedup();
        marks
    }

    /// Titles are translated, and each language quotes the same limits.
    #[test]
    fn languages_say_the_same() {
        for rule in RULES.iter() {
            let (en, es) = (rule.text(Lang::En), rule.text(Lang::Es));
            assert_ne!(es.title, en.title, "{}: in English", rule.code);
            assert_eq!(marks(es), marks(en), "{}", rule.code);
        }
    }

    /// A limit is quoted by its name, never by its number: people can change
    /// it. And the texts of some rule have to say it.
    #[test]
    fn every_limit_is_quoted() {
        let quoted: Vec<_> = RULES
            .iter()
            .flat_map(|rule| marks(rule.text(Lang::En)))
            .collect();
        for limit in limits() {
            assert!(quoted.contains(&limit.name), "{} is not said", limit.name);
        }
    }

    #[test]
    fn texts_say_the_limits_of_the_crawl() {
        let said = |code, lang, limits: &Limits| {
            let rule = rule_for(code).unwrap();
            let texts = explanation_for(rule, lang, limits);
            (title_for(rule, lang, limits).into_owned(), texts)
        };
        let mut limits = Limits::default();
        let (title, _) = said("title-too-long", Lang::En, &limits);
        assert_eq!(title, "Title longer than 60 characters");
        let (title, _) = said("slow-response", Lang::Es, &limits);
        assert_eq!(title, "El servidor tardó más de 2 segundos en responder");
        let (title, _) = said("deep-page", Lang::En, &limits);
        assert_eq!(title, "More than 4 clicks away from the start page");

        limits.set(&TITLE_MAX, 65);
        limits.set(&DESCRIPTION_MIN, 50);
        limits.set(&SLOW_MS, 1500);
        let (title, texts) = said("title-too-long", Lang::En, &limits);
        assert_eq!(title, "Title longer than 65 characters");
        assert_eq!(
            texts.meaning,
            "The title of the page has more than 65 characters."
        );
        let (_, texts) = said("missing-title", Lang::Es, &limits);
        assert!(texts.fix.contains("entre 20 y 65 caracteres"));
        let (_, texts) = said("missing-description", Lang::En, &limits);
        assert!(texts.fix.contains("between 50 and 160 characters"));
        let (title, _) = said("slow-response", Lang::Es, &limits);
        assert_eq!(title, "El servidor tardó más de 1,5 segundos en responder");
    }

    #[test]
    fn numbers_are_written_as_in_each_language() {
        for (n, en, es) in [
            (0, "0", "0"),
            (1234, "1234", "1234"),
            (12345, "12345", "12.345"),
            (100_000, "100000", "100.000"),
            (1_234_567, "1234567", "1.234.567"),
        ] {
            assert_eq!(Lang::En.number(n as usize), en);
            assert_eq!(Lang::Es.number(n as usize), es);
        }
        assert_eq!(Lang::En.decimal("9.4".into()), "9.4");
        assert_eq!(Lang::Es.decimal("9.4".into()), "9,4");
    }

    #[test]
    fn languages_are_found_by_their_code() {
        for &lang in Lang::ALL {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
        }
        assert_eq!(Lang::from_code("xx"), None);
    }
}
