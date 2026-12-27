//! Custom extraction: fields that people name in the settings file, and that
//! are taken from every page with a CSS selector or a regular expression.
//!
//! ```toml
//! [extract]
//! price = { css = ".price" }
//! author = { css = 'meta[name="author"]', attribute = "content" }
//! sku = { regex = 'SKU: (\w+)' }
//! ```
//!
//! What people write here can be as slow as they like, and the crawl cannot
//! wait for it. Regular expressions have no exponential cases in the engine used
//! here, but on a large page a bad one can still take minutes, and so can a
//! selector. So each field has [`TIME_MAX`] for each page, and the first time it
//! is not enough it is not looked for any more.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use regex::{Regex, RegexBuilder};
use scraper::error::SelectorErrorKind;
use scraper::{Html, Selector};
use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
use serde::ser::{Serialize, Serializer};

/// For one field on one page. The usual is a few milliseconds.
const TIME_MAX: Duration = Duration::from_secs(5);
/// Selectors go through the page by recursion, and one with thousands of nested
/// elements would end the whole program for lack of stack. Only what is used of
/// it takes memory.
const STACK_BYTES: usize = 64 * 1024 * 1024;
/// Values kept of one field on one page.
pub const VALUES_MAX: usize = 100;
/// Characters kept of each value.
pub const VALUE_CHARS_MAX: usize = 5000;
/// Memory that an expression can take once it is compiled.
const REGEX_BYTES_MAX: usize = 2 * 1024 * 1024;

/// A field, as it is written in the settings file.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Spec {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub css: Option<String>,
    /// The attribute to take, instead of the text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribute: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regex: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Contents {
    css: Option<String>,
    attribute: Option<String>,
    regex: Option<String>,
}

impl Spec {
    /// How it is written in the settings file.
    pub fn line(&self) -> String {
        let text = |text: &str| toml::Value::String(text.into()).to_string();
        let pairs = [
            ("css", &self.css),
            ("attribute", &self.attribute),
            ("regex", &self.regex),
        ];
        let pairs: Vec<String> = pairs
            .iter()
            .filter_map(|(key, value)| Some(format!("{key} = {}", text(value.as_deref()?))))
            .collect();
        format!("{} = {{ {} }}\n", text(&self.name), pairs.join(", "))
    }
}

#[derive(Debug)]
enum How {
    Css(Selector, Option<String>),
    Regex(Regex),
}

#[derive(Debug)]
struct Field {
    spec: Spec,
    how: How,
    /// It took too long on some page.
    off: AtomicBool,
}

/// Why a selector is wrong, in our own words: those of the library are for
/// whoever writes programs with it.
fn selector_problem(error: &SelectorErrorKind) -> &'static str {
    match error {
        SelectorErrorKind::EndOfLine => "it ends too soon",
        SelectorErrorKind::UnexpectedSelectorParseError(_) => {
            "part of it is wrong, or only works in a browser"
        }
        _ => "it has something that cannot be there",
    }
}

impl Field {
    fn new(name: &str, value: &toml::Value) -> Result<Self> {
        if name.trim().is_empty() {
            bail!("a field needs a name");
        }
        // The first column of the file it goes to.
        if name.eq_ignore_ascii_case("url") {
            bail!("a field cannot be called '{name}': that column is the address of the page");
        }
        let contents: Contents = value.clone().try_into().map_err(|error: toml::de::Error| {
            anyhow!(
                "the field '{name}' is written as {{ css = '…' }}, {{ css = '…', attribute = '…' }} \
                 or {{ regex = '…' }}: {}",
                error.message()
            )
        })?;
        let Contents {
            css,
            attribute,
            regex,
        } = contents;
        let how = match (&css, &regex) {
            (Some(css), None) => {
                let selector = Selector::parse(css).map_err(|error| {
                    let problem = selector_problem(&error);
                    anyhow!(
                        "'{css}', in the field '{name}', is not a valid CSS selector: {problem}"
                    )
                })?;
                How::Css(selector, attribute.clone())
            }
            (None, Some(_)) if attribute.is_some() => {
                bail!("'attribute', in the field '{name}', only goes with 'css'")
            }
            (None, Some(pattern)) => {
                let regex = RegexBuilder::new(pattern)
                    .size_limit(REGEX_BYTES_MAX)
                    .build();
                let regex = regex.map_err(|error| match error {
                    regex::Error::CompiledTooBig(_) => {
                        anyhow!("the regular expression of the field '{name}' is too large")
                    }
                    error => anyhow!(error).context(format!(
                        "'{pattern}', in the field '{name}', is not a valid regex"
                    )),
                })?;
                How::Regex(regex)
            }
            _ => bail!("the field '{name}' needs either 'css' or 'regex'"),
        };
        Ok(Self {
            spec: Spec {
                name: name.into(),
                css,
                attribute,
                regex,
            },
            how,
            off: AtomicBool::new(false),
        })
    }

    /// Everything it finds. `doc` is `html` once it has been parsed.
    fn values(&self, html: &str, doc: Option<&Html>) -> Vec<String> {
        let found: &mut dyn Iterator<Item = String> = match (&self.how, doc) {
            (How::Regex(regex), _) => &mut regex.captures_iter(html).map(|caps| {
                // The first group or, if there is none, all of it.
                let value = if caps.len() > 1 {
                    caps.get(1)
                } else {
                    caps.get(0)
                };
                value.map_or("", |value| value.as_str()).to_string()
            }),
            (How::Css(selector, None), Some(doc)) => {
                &mut doc.select(selector).map(|el| el.text().collect())
            }
            (How::Css(selector, Some(attribute)), Some(doc)) => &mut doc
                .select(selector)
                .filter_map(|el| el.value().attr(attribute).map(String::from)),
            (How::Css(..), None) => return Vec::new(),
        };
        found
            .map(|value| {
                let words: Vec<&str> = value.split_whitespace().collect();
                match words.join(" ") {
                    long if long.len() > VALUE_CHARS_MAX => {
                        long.chars().take(VALUE_CHARS_MAX).collect()
                    }
                    value => value,
                }
            })
            .filter(|value| !value.is_empty())
            .take(VALUES_MAX)
            .collect()
    }
}

/// The fields to take from every page.
#[derive(Debug, Clone, Default)]
pub struct Extraction(Arc<Vec<Field>>);

impl Extraction {
    /// Read the `[extract]` table of a settings file.
    pub(crate) fn from_table(table: &toml::Table) -> Result<Self> {
        let fields = table.iter().map(|(name, value)| Field::new(name, value));
        let fields = fields.collect::<Result<Vec<_>>>().context("in [extract]")?;
        Ok(Self(Arc::new(fields)))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn specs(&self) -> impl Iterator<Item = &Spec> {
        self.0.iter().map(|field| &field.spec)
    }

    /// What the fields find in `html`. It waits for them, but not forever.
    pub(crate) fn run(&self, html: &str) -> Extracted {
        self.run_within(html, TIME_MAX)
    }

    fn run_within(&self, html: &str, time: Duration) -> Extracted {
        let count = self.0.len();
        let mut found: Vec<Option<Vec<String>>> = vec![None; count];
        let html: Arc<str> = html.into();
        let mut next = 0;
        while next < count {
            // A thread cannot be stopped: one that takes too long is left behind,
            // and dies with the program. The field is not looked for again, so
            // there are few of them: one for each page that was being read then.
            let (send, receive) = mpsc::channel();
            let (fields, html, from) = (self.0.clone(), html.clone(), next);
            let thread = std::thread::Builder::new().stack_size(STACK_BYTES);
            let _ = thread.spawn(move || {
                let mut doc = None;
                for (i, field) in fields.iter().enumerate().skip(from) {
                    let mut values = None;
                    if !field.off.load(Ordering::Relaxed) {
                        if matches!(field.how, How::Css(..)) {
                            doc.get_or_insert_with(|| Html::parse_document(&html));
                        }
                        values = Some(field.values(&html, doc.as_ref()));
                    }
                    if send.send((i, values)).is_err() {
                        return;
                    }
                }
            });
            while next < count {
                match receive.recv_timeout(time) {
                    Ok((i, values)) => {
                        found[i] = values;
                        next = i + 1;
                    }
                    Err(_) => {
                        self.0[next].off.store(true, Ordering::Relaxed);
                        next += 1;
                        break;
                    }
                }
            }
        }
        let names = self.specs().map(|spec| spec.name.clone());
        Extracted(names.zip(found).collect())
    }
}

/// What was found on one page: every field with its values, in the order of the
/// settings file. `None` when it took too long, there or on a page before.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Extracted(pub Vec<(String, Option<Vec<String>>)>);

impl Extracted {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Serialize for Extracted {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(self.0.iter().map(|(name, values)| (name, values)))
    }
}

/// The fields keep the order in which they are written.
impl<'de> Deserialize<'de> for Extracted {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Fields;

        impl<'de> Visitor<'de> for Fields {
            type Value = Extracted;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("the fields that were extracted")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Extracted, A::Error> {
                let mut fields = Vec::new();
                while let Some(field) = map.next_entry()? {
                    fields.push(field);
                }
                Ok(Extracted(fields))
            }
        }

        d.deserialize_map(Fields)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    fn extraction(text: &str) -> Result<Extraction> {
        Extraction::from_table(&text.parse().unwrap())
    }

    #[test]
    fn text_attributes_and_expressions() {
        let extraction = extraction(
            r#"
            price = { css = ".price" }
            image = { css = "img", attribute = "src" }
            sku = { regex = 'SKU: (\w+)' }
            year = { regex = '20\d\d' }
            none = { css = "table" }
            "#,
        )
        .unwrap();
        let html = r#"<html><body><p class="price"> 12 <b>€</b>
            </p><p class=price>15 €</p><p class="price"> </p><img src="/a.png"><img alt="">
            <!-- SKU: A1 --> SKU: B2 in 2026</body></html>"#;
        assert_eq!(
            serde_json::to_string(&extraction.run(html)).unwrap(),
            r#"{"price":["12 €","15 €"],"image":["/a.png"],"sku":["A1","B2"],"year":["2026"],"none":[]}"#
        );
    }

    #[test]
    fn what_is_kept_has_a_limit() {
        let extraction = extraction("all = { regex = '(?s).+' }\neach = { regex = 'ñ' }").unwrap();
        let found = extraction.run(&"ñ".repeat(VALUE_CHARS_MAX + 1)).0;
        let all = found[0].1.as_ref().unwrap();
        assert_eq!(all[0].chars().count(), VALUE_CHARS_MAX);
        assert_eq!(found[1].1.as_ref().unwrap().len(), VALUES_MAX);
    }

    #[test]
    fn mistakes_are_told_with_the_name_of_the_field() {
        for (text, said) in [
            (
                "a = { css = 'p[' }",
                "'p[', in the field 'a', is not a valid CSS selector",
            ),
            ("a = { css = 'p:contains(x)' }", "only works in a browser"),
            ("a = { css = '' }", "is not a valid CSS selector"),
            (
                "a = { regex = '(' }",
                "'(', in the field 'a', is not a valid regex",
            ),
            (
                r"a = { regex = '(\w{900}){900}' }",
                "of the field 'a' is too large",
            ),
            (
                "a = { regex = 'x', attribute = 'y' }",
                "only goes with 'css'",
            ),
            ("a = { regex = 'x', css = 'y' }", "either 'css' or 'regex'"),
            ("a = {}", "either 'css' or 'regex'"),
            ("a = { xpath = '//p' }", "unknown field `xpath`"),
            ("a = '.price'", "the field 'a' is written as { css = '…' }"),
            ("URL = { css = 'p' }", "cannot be called 'URL'"),
            ("' ' = { css = 'p' }", "needs a name"),
        ] {
            let error = format!("{:#}", extraction(text).unwrap_err());
            assert!(error.contains(said), "{text}: '{said}' not in: {error}");
        }
    }

    #[test]
    fn a_field_can_be_written_back() {
        let text = r#""a b" = { regex = "it's \"x\" \\d" }"#;
        let read = extraction(text).unwrap();
        let line: String = read.specs().map(Spec::line).collect();
        let again = extraction(&line).unwrap();
        assert!(read.specs().eq(again.specs()), "{line}");
    }

    /// For each letter, the expression reads all the ones that follow, and what it
    /// finds is empty. One slow field neither stops the page nor takes the others with it.
    #[test]
    fn a_slow_field_is_left_behind() {
        let extraction = extraction(
            r"
            before = { regex = 'end' }
            slow = { regex = '()(?:.*[^A-Z\n]|[A-Z])' }
            after = { css = 'title' }
            ",
        )
        .unwrap();
        let html = format!("<title>T</title>\n{}\nend", "A".repeat(1_000_000));
        let started = Instant::now();
        // Long enough for the page to be parsed on a busy computer.
        let first = extraction.run_within(&html, Duration::from_secs(1)).0;
        assert!(started.elapsed() < Duration::from_secs(10));
        assert_eq!(first[0].1.as_deref(), Some(&["end".to_string()][..]));
        assert_eq!(first[1].1, None, "it was not slow");
        assert_eq!(first[2].1.as_deref(), Some(&["T".to_string()][..]));

        let second = extraction.run("<title>U</title>").0;
        assert_eq!(second[1].1, None);
        assert_eq!(second[2].1.as_deref(), Some(&["U".to_string()][..]));
    }

    /// It used to end the whole program, for lack of stack.
    #[test]
    fn a_page_with_many_nested_elements() {
        let extraction = extraction("deep = { css = 'body:has(b)' }").unwrap();
        let html = "<div><i>a</i>".repeat(6000);
        let found = extraction.run_within(&html, Duration::from_secs(60)).0;
        assert_eq!(found[0].1, Some(Vec::new()));
    }
}
