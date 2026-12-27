//! What the pages that the program writes have in common: they are one file
//! that opens offline, and nothing taken from the crawled site can run in them.
//!
//! A page is a template with places marked `{{like_this}}`, where its style, its
//! script, its words, the typefaces and the data go. What comes from the site
//! only travels in the data block, as JSON in which no character can end the
//! element that holds it ([`ScriptSafe`]); the script escapes it before drawing
//! it, and the page forbids any script but its own.

use std::borrow::Cow;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{self, Write};

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use serde::{Serialize, Serializer};

use crate::detail::{Detail, Part};
use crate::explanations::Lang;
use crate::{BRAND, REPOSITORY};

/// The look of all the pages.
pub const CSS: &str = include_str!("assets/report.css");
/// What their scripts have in common. It goes before them.
pub const SHARED: &str = include_str!("assets/shared.js");

/// Texts taken from a page are cut at this length, so that one page with a
/// huge title cannot make the report unreadable.
pub const TEXT_MAX: usize = 1000;

struct Face {
    family: &'static str,
    weight: u16,
    woff2: &'static [u8],
}

const FACES: [Face; 3] = [
    Face {
        family: "Barlow Condensed",
        weight: 700,
        woff2: include_bytes!("assets/fonts/BarlowCondensed-Bold.latin.woff2"),
    },
    Face {
        family: "Barlow",
        weight: 500,
        woff2: include_bytes!("assets/fonts/Barlow-Medium.latin.woff2"),
    },
    Face {
        family: "Barlow",
        weight: 600,
        woff2: include_bytes!("assets/fonts/Barlow-SemiBold.latin.woff2"),
    },
];

/// Travels in every report: the licence asks for the notice to go with the
/// fonts.
const FONTS_NOTICE: &str = "\
/* Barlow 1.408, by Jeremy Tribby, cut to Latin characters by Google Fonts.
   Copyright 2017 The Barlow Project Authors (https://github.com/jpt/barlow).
   SIL Open Font License 1.1: https://openfontlicense.org

   The ascent and descent are those of Bahnschrift, the next face in the list,
   so a line of text sits at the same height with either of them. */
";

/// What a viewer that does not run scripts shows, such as the preview of an
/// attachment.
fn no_script(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "This report needs JavaScript. Open the file in a web browser.",
        Lang::Es => "Este informe necesita JavaScript. Abre el archivo en un navegador.",
    }
}

/// Write `template` to `out`, in which `piece` writes what goes in each place
/// that is not common to all the pages.
pub fn fill<W: Write>(
    out: &mut W,
    template: &str,
    lang: Lang,
    mut piece: impl FnMut(&str, &mut W) -> io::Result<()>,
) -> io::Result<()> {
    let nonce = nonce();
    // The markers are looked for in the template only, never in what takes
    // their place.
    let mut rest = template;
    while let Some((before, marked)) = rest.split_once("{{") {
        let (name, after) = marked.split_once("}}").expect("a marker is closed");
        out.write_all(before.as_bytes())?;
        match name {
            "brand" => out.write_all(BRAND.as_bytes())?,
            "repository" => out.write_all(REPOSITORY.as_bytes())?,
            "repository_short" => {
                out.write_all(REPOSITORY.trim_start_matches("https://").as_bytes())?;
            }
            "lang" => out.write_all(lang.code().as_bytes())?,
            "nonce" => out.write_all(nonce.as_bytes())?,
            "noscript" => out.write_all(no_script(lang).as_bytes())?,
            "fonts" => write_fonts(out)?,
            "shared" => out.write_all(SHARED.as_bytes())?,
            _ => piece(name, out)?,
        }
        rest = after;
    }
    out.write_all(rest.as_bytes())
}

fn write_fonts(out: &mut impl Write) -> io::Result<()> {
    out.write_all(FONTS_NOTICE.as_bytes())?;
    for face in &FACES {
        write!(
            out,
            "@font-face {{\n  \
             font-family: \"{}\"; font-weight: {}; font-display: block;\n  \
             ascent-override: 79.4%; descent-override: 20.6%; line-gap-override: 0%;\n  \
             src: url(data:font/woff2;base64,{}) format(\"woff2\");\n}}\n",
            face.family,
            face.weight,
            BASE64_STANDARD.encode(face.woff2)
        )?;
    }
    Ok(())
}

/// The key that lets the scripts of the page run, and no other. It is made
/// after the crawl, so no crawled page can know it.
fn nonce() -> String {
    // Every `RandomState` has its own random keys.
    let random = || RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", random(), random())
}

pub fn write_data(out: &mut impl Write, data: &impl Serialize) -> io::Result<()> {
    let mut serializer = serde_json::Serializer::with_formatter(out, ScriptSafe);
    data.serialize(&mut serializer).map_err(io::Error::from)
}

/// JSON that can sit inside a `<script>` element whatever its strings say:
/// `</script>` and `<!--` cannot appear in it. U+2028 and U+2029, which end a
/// line in some JavaScript engines, are escaped as well.
struct ScriptSafe;

impl serde_json::ser::Formatter for ScriptSafe {
    fn write_string_fragment<W>(&mut self, writer: &mut W, fragment: &str) -> io::Result<()>
    where
        W: ?Sized + Write,
    {
        let mut rest = fragment;
        while let Some(at) = rest.find(['<', '>', '&', '\u{2028}', '\u{2029}']) {
            let c = rest[at..].chars().next().expect("a character was found");
            writer.write_all(&rest.as_bytes()[..at])?;
            write!(writer, "\\u{:04x}", u32::from(c))?;
            rest = &rest[at + c.len_utf8()..];
        }
        writer.write_all(rest.as_bytes())
    }
}

/// A piece of a detail: our words as a string, one of the URLs of the data as
/// its position, another URL as `["https://…"]` and words of the page as
/// `{"q": "…"}`.
pub enum Piece<'a> {
    Text(String),
    Page(usize),
    Url(&'a str),
    Quote(Cow<'a, str>),
}

impl Serialize for Piece<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Piece::Text(text) => s.serialize_str(text),
            Piece::Page(page) => page.serialize(s),
            Piece::Url(url) => [url].serialize(s),
            Piece::Quote(text) => s.collect_map([("q", text)]),
        }
    }
}

/// The pieces of `detail`. `index` has the positions of the URLs.
pub fn pieces<'a>(detail: &'a Detail, index: &HashMap<&str, usize>, lang: Lang) -> Vec<Piece<'a>> {
    let parts = detail.parts(lang).into_iter();
    parts
        .map(|part| match part {
            Part::Text(text) => Piece::Text(text),
            Part::Quote(text) => Piece::Quote(clip(text).0),
            Part::Url(url) => match index.get(url) {
                Some(&at) => Piece::Page(at),
                None => Piece::Url(url),
            },
        })
        .collect()
}

pub fn is_false(value: &bool) -> bool {
    !value
}

pub fn is_zero(value: &usize) -> bool {
    *value == 0
}

/// `text` cut at [`TEXT_MAX`] characters, and its length if it was cut.
pub fn clip(text: &str) -> (Cow<'_, str>, Option<usize>) {
    match text.char_indices().nth(TEXT_MAX) {
        None => (Cow::Borrowed(text), None),
        Some((end, _)) => (
            Cow::Owned(format!("{}…", &text[..end])),
            Some(text.chars().count()),
        ),
    }
}

pub fn clipped(text: &Option<String>) -> Option<Cow<'_, str>> {
    text.as_deref().map(|text| clip(text).0)
}

#[cfg(test)]
pub mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// The keys of the object a file of words returns, with the ones they are
    /// inside of (`about.crawl`). It knows just enough JavaScript for these
    /// files: strings, templates, comments and brackets.
    pub fn keys(words: &str) -> BTreeSet<String> {
        let start = words.find("return {\n").expect("the object") + "return ".len();
        let code: Vec<char> = words[start..].chars().collect();
        let mut keys = BTreeSet::new();
        // The brackets that are open, each with the key it is the value of.
        let mut open: Vec<(char, String)> = Vec::new();
        // Strings and words since the last sign, and that sign.
        let (mut word, mut key, mut last) = (String::new(), String::new(), ' ');
        let mut i = 0;
        while i < code.len() {
            let c = code[i];
            let rest = |text: &str| code[i..].iter().take(text.len()).copied().eq(text.chars());
            if rest("//") {
                while code[i] != '\n' {
                    i += 1;
                }
            } else if rest("/**") {
                while !(code[i] == '*' && code[i + 1] == '/') {
                    i += 1;
                }
                i += 1;
            } else if c == '\'' || c == '`' {
                // The `${…}` of a template can have another one inside.
                let mut depth = 0;
                let mut text = String::new();
                i += 1;
                while depth > 0 || code[i] != c {
                    match code[i] {
                        '\\' => i += 1,
                        '{' if depth > 0 || code[i - 1] == '$' => depth += 1,
                        '}' if depth > 0 => depth -= 1,
                        _ => {}
                    }
                    text.push(code[i]);
                    i += 1;
                }
                word = text;
            } else if c.is_alphanumeric() || c == '_' {
                if i > 0 && !(code[i - 1].is_alphanumeric() || code[i - 1] == '_') {
                    word.clear();
                }
                word.push(c);
            } else if !c.is_whitespace() {
                let object = open.last().is_some_and(|(bracket, _)| *bracket == '{');
                // `name:` and `name,` after a bracket or a comma.
                if object && matches!(last, '{' | ',') && matches!(c, ':' | ',') && !word.is_empty()
                {
                    let path: Vec<&str> = open
                        .iter()
                        .map(|(_, key)| key.as_str())
                        .filter(|key| !key.is_empty())
                        .chain([word.as_str()])
                        .collect();
                    keys.insert(path.join("."));
                    key = word.clone();
                }
                match c {
                    '{' | '(' | '[' => {
                        let own = if last == ':' {
                            key.clone()
                        } else {
                            String::new()
                        };
                        open.push((c, own));
                    }
                    '}' | ')' | ']' => {
                        open.pop();
                        if open.is_empty() {
                            break;
                        }
                    }
                    _ => {}
                }
                word.clear();
                last = c;
            }
            i += 1;
        }
        keys
    }

    /// A page is one file: nothing in it is loaded from anywhere, and no piece
    /// can end the element it is put in.
    pub fn no_piece_ends_its_element(page: &str, styles: &[&str], scripts: &[&str]) {
        for piece in styles.iter().chain(scripts).chain(&[SHARED]) {
            let start: String = piece.chars().take(40).collect();
            let piece = piece.to_ascii_lowercase();
            for bad in [
                "</script", "</style", "<!--", "@import", "fetch(", "import(",
            ] {
                assert!(!piece.contains(bad), "{start}: {bad}");
            }
        }
        for style in styles {
            assert!(!style.contains("url("));
        }
        for bad in [" src=", "<link", "@import", "<iframe", "<img"] {
            assert!(!page.contains(bad), "page: {bad}");
        }
        // The name of the program is not in what all the pages share.
        assert!(!SHARED.to_lowercase().contains(crate::NAME));
    }

    fn json(value: &impl Serialize) -> String {
        let mut out = Vec::new();
        write_data(&mut out, value).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn no_string_can_leave_the_data_block() {
        let hostile = "</script><script>alert(1)</script><!-- & \u{2028}\u{2029} \"\\\0ñ😀";
        let written = json(&[hostile]);
        assert!(!written.contains(['<', '>', '&', '\u{2028}', '\u{2029}', '\0']));
        assert!(written.contains(r"\u003c/script\u003e") && written.contains(r"\u2028\u2029"));
        let read: Vec<String> = serde_json::from_str(&written).unwrap();
        assert_eq!(read, [hostile]);
    }

    #[test]
    fn long_texts_are_cut_and_say_so() {
        assert_eq!(clip("short"), ("short".into(), None));
        let exact = "ñ".repeat(TEXT_MAX);
        assert_eq!(clip(&exact), (exact.as_str().into(), None));
        let long = "ñ".repeat(TEXT_MAX + 1);
        let (cut, length) = clip(&long);
        assert_eq!(cut, format!("{exact}…"));
        assert_eq!(length, Some(TEXT_MAX + 1));
    }

    #[test]
    fn nonces_are_not_repeated() {
        assert_eq!(nonce().len(), 32);
        assert_ne!(nonce(), nonce());
    }
}
