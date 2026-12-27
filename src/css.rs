//! What a style sheet loads: the ones it imports, and its fonts.
//!
//! It is not a CSS parser. It looks for `@import` and for the `src` of each
//! `@font-face`, without being fooled by comments nor strings.

use std::sync::LazyLock;

use regex::Regex;
use url::Url;

use crate::model::{Load, LoadKind};
use crate::urls;

/// A comment, a string, an address without quotes, or the signs that give a
/// style sheet its shape.
static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?isx)
        /\* .*? (?: \*/ | \z)
        | (?P<url> \burl\( \s* ) (?: "(?P<d>(?:\\.|[^"\\])*)" | '(?P<s>(?:\\.|[^'\\])*)' | (?P<bare>(?:\\.|[^)"'\\])*) ) \s* \)?
        | " (?P<string>(?:\\.|[^"\\\n])*) "?
        | ' (?P<string1>(?:\\.|[^'\\\n])*) '?
        | \bformat\( \s* ["']? (?P<format>[a-z0-9-]+) ["']? \s* \)?
        | @import \b (?P<import>)
        | @font-face \b (?P<face>)
        | (?P<src> \bsrc \s* : )
        | (?P<sign> [{};,] )
        "#,
    )
    .expect("valid regex")
});

/// One of the addresses of a font.
struct Source {
    url: String,
    format: String,
}

impl Source {
    /// Only very old browsers load these.
    fn is_old(&self) -> bool {
        let path = self.url.split(['?', '#']).next().unwrap_or_default();
        let path = path.to_ascii_lowercase();
        matches!(self.format.as_str(), "embedded-opentype" | "svg")
            || path.ends_with(".eot")
            || path.ends_with(".svg")
    }
}

/// What the style sheet `css`, whose address is `base`, loads. Of each font,
/// the file that a browser of today would choose: the first one that is not
/// for the old ones.
pub fn loads(css: &str, base: &Url) -> Vec<Load> {
    let mut found = Vec::new();
    let mut add = |kind, url: &str| {
        if let Some(url) = urls::resolve(base, &unescape(url)) {
            let url = url.into();
            found.push(Load { url, kind });
        }
    };

    let mut importing = false;
    // Inside a `@font-face`: its last `src`, which is the one that counts.
    let mut face: Option<Vec<Source>> = None;
    let mut in_src = false;
    for token in TOKEN.captures_iter(css) {
        let text = |name| token.name(name).map(|text| text.as_str());
        let has = |name| token.name(name).is_some();
        if has("import") {
            importing = true;
        } else if has("face") {
            (face, in_src) = (Some(Vec::new()), false);
        } else if has("src") {
            if let Some(sources) = &mut face {
                sources.clear();
                in_src = true;
            }
        } else if let Some(format) = text("format") {
            if in_src && let Some(last) = face.as_mut().and_then(|sources| sources.last_mut()) {
                last.format = format.to_ascii_lowercase();
            }
        } else if let Some(sign) = text("sign") {
            match sign {
                ";" => (importing, in_src) = (false, false),
                "}" => {
                    in_src = false;
                    if let Some(sources) = face.take()
                        && let Some(font) = sources.iter().find(|source| !source.is_old())
                    {
                        add(LoadKind::Font, &font.url);
                    }
                }
                _ => {}
            }
        } else if let Some(url) = ["d", "s", "bare", "string", "string1"]
            .into_iter()
            .find_map(text)
        {
            if importing {
                // What follows is a condition: the media, the layer.
                importing = false;
                add(LoadKind::Stylesheet, url);
            } else if in_src
                && has("url")
                && let Some(sources) = &mut face
            {
                sources.push(Source {
                    url: url.trim().to_string(),
                    format: String::new(),
                });
            }
        }
    }
    found
}

/// CSS escapes: `\` and a sign, or `\` and the number of the character.
fn unescape(text: &str) -> String {
    static ESCAPE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?s)\\(?:([0-9a-fA-F]{1,6})\s?|(.))").expect("valid regex"));
    let plain = ESCAPE.replace_all(text, |caps: &regex::Captures| match caps.get(1) {
        Some(code) => u32::from_str_radix(code.as_str(), 16)
            .ok()
            .and_then(char::from_u32)
            .unwrap_or('\u{fffd}')
            .to_string(),
        None => caps[2].to_string(),
    });
    plain.into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(css: &str) -> Vec<(LoadKind, String)> {
        loads(css, &Url::parse("https://a.com/css/main.css").unwrap())
            .into_iter()
            .map(|load| (load.kind, load.url.replace("https://a.com", "")))
            .collect()
    }

    fn font(url: &str) -> (LoadKind, String) {
        (LoadKind::Font, url.into())
    }

    fn sheet(url: &str) -> (LoadKind, String) {
        (LoadKind::Stylesheet, url.into())
    }

    #[test]
    fn imports() {
        for (css, url) in [
            ("@import 'reset.css';", "/css/reset.css"),
            ("@import \"/a.css\" screen;", "/a.css"),
            ("@import url(a.css);", "/css/a.css"),
            (
                "@IMPORT URL( 'a.css' ) layer(base) supports(display: grid);",
                "/css/a.css",
            ),
            ("@charset 'utf-8';@import url(a.css?v=1);", "/css/a.css?v=1"),
            // Without its last sign, as browsers accept it.
            ("@import 'a.css'", "/css/a.css"),
        ] {
            assert_eq!(read(css), [sheet(url)], "{css}");
        }
        assert_eq!(
            read("@import 'a.css';@import url(b.css);"),
            [sheet("/css/a.css"), sheet("/css/b.css")]
        );
    }

    #[test]
    fn one_file_for_each_font() {
        for (css, url) in [
            (
                "@font-face{font-family:A;src:url(../f/a.woff2) format('woff2'),url(../f/a.woff) format('woff')}",
                "/f/a.woff2",
            ),
            // The way it was done for Internet Explorer: the last `src` counts.
            (
                "@font-face { font-family: 'A'; src: url('a.eot'); \
                 src: url('a.eot?#iefix') format('embedded-opentype'), \
                 url(\"a.woff\") format(\"woff\"), url('a.svg#a') format('svg'); font-weight: 400 }",
                "/css/a.woff",
            ),
            ("@font-face{src:local('A'),url(a.ttf)}", "/css/a.ttf"),
            ("@font-face{src:url( a\\(1\\).ttf )}", "/css/a(1).ttf"),
            // A `;` in an address does not end it.
            ("@font-face{src:url('a;b.woff2')}", "/css/a;b.woff2"),
        ] {
            assert_eq!(read(css), [font(url)], "{css}");
        }
        let two = "@media print{@font-face{src:url(a.woff2)}}@font-face{src:url(/b.woff2)}";
        assert_eq!(read(two), [font("/css/a.woff2"), font("/b.woff2")]);
    }

    #[test]
    fn nothing_else_is_loaded() {
        for css in [
            "",
            "body{background:url(bg.png)}",
            "/* @import 'a.css'; @font-face{src:url(a.woff2)} */",
            "/* not closed @import 'a.css';",
            ".a::before{content:\"@import 'a.css'; /*\"} .b{color:red}",
            "@font-face{src:url(data:font/woff2;base64,d09GMgABAAAA)}",
            "@font-face{src:url(a.eot)}",
            "@font-face{font-family:A;src:local(A)} .a{background:url(x.woff2)}",
            ".src:hover{background:url(a.woff2)}",
            "@import '';",
            "@font-face{src:",
        ] {
            assert_eq!(read(css), [], "{css}");
        }
    }
}
