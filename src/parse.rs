//! Reads the SEO-relevant parts of an HTML document.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;

use ego_tree::iter::Edge;
use encoding_rs::{Encoding, UTF_8};
use regex::bytes::Regex as BytesRegex;
use scraper::{ElementRef, Html, Node, Selector};
use url::Url;

use crate::model::{Hreflang, HtmlData, Link, LinkKind, Load, LoadKind, MetaRefresh, add_name};
use crate::{css, json_ld, main_text, urls};

macro_rules! selector {
    ($name:ident, $css:literal) => {
        static $name: LazyLock<Selector> =
            LazyLock::new(|| Selector::parse($css).expect("valid selector"));
    };
}

selector!(BASE, "base[href]");
selector!(TITLE, "head > title");
selector!(DESCRIPTION, r#"meta[name="description" i]"#);
selector!(ROBOTS, r#"meta[name="robots" i]"#);
selector!(CANONICAL, r#"link[rel~="canonical" i][href]"#);
selector!(REFRESH, r#"meta[http-equiv="refresh" i][content]"#);
selector!(HREFLANG, r#"link[rel~="alternate" i][hreflang][href]"#);
selector!(VIEWPORT, r#"meta[name="viewport" i]"#);
selector!(OPEN_GRAPH, r#"meta[property^="og:" i]"#);
selector!(JSON_LD, r#"script[type="application/ld+json" i]"#);
selector!(HTML, "html");
selector!(BODY, "body");
selector!(H1, "h1");
selector!(H2, "h2");
selector!(ANCHOR, "a[href]");
selector!(IMG, "img");
selector!(LABELLED, "a[href][aria-labelledby]");
selector!(WITH_ID, "[id]");
selector!(
    SUBRESOURCE,
    r#"img[src], script[src], iframe[src], source[src], video[src], audio[src], link[rel~="stylesheet" i][href]"#
);
selector!(STYLE, "style");
selector!(
    LOADED,
    r#"script[src], link[rel~="stylesheet" i][href], link[rel~="preload" i][href], link[rel~="modulepreload" i][href]"#
);

static META_CHARSET: LazyLock<BytesRegex> = LazyLock::new(|| {
    BytesRegex::new(r#"(?i)<meta[^>]+charset\s*=\s*["']?\s*([a-z0-9_\-:.]+)"#).expect("valid regex")
});

/// Turn the response body into text, honouring the charset declared in the
/// `Content-Type` header or, failing that, in a `<meta>` tag. A byte-order
/// mark wins over both. Defaults to UTF-8.
pub fn decode(bytes: &[u8], content_type: Option<&str>) -> String {
    let from_header = content_type.and_then(|ct| {
        ct.split(';')
            .filter_map(|part| part.trim().split_once('='))
            .find(|(key, _)| key.trim().eq_ignore_ascii_case("charset"))
            .map(|(_, value)| value.trim().trim_matches(['"', '\'']).as_bytes().to_vec())
    });
    let label = from_header.or_else(|| {
        let head = &bytes[..bytes.len().min(4096)];
        META_CHARSET.captures(head).map(|caps| caps[1].to_vec())
    });
    let encoding = label
        .and_then(|label| Encoding::for_label(&label))
        .unwrap_or(UTF_8);
    encoding.decode(bytes).0.into_owned()
}

/// Collapse runs of whitespace and trim.
fn clean(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn text_of(el: ElementRef) -> String {
    clean(&el.text().collect::<String>())
}

fn non_empty(text: String) -> Option<String> {
    (!text.is_empty()).then_some(text)
}

/// Whether what is inside this element is code, not text.
fn is_code(tag: &str) -> bool {
    matches!(tag, "script" | "style" | "noscript" | "template")
}

/// The pieces of text inside `el`, except the ones inside a `skipped` element.
fn texts_of(el: ElementRef<'_>, skipped: fn(&str) -> bool) -> Vec<&str> {
    let mut texts = Vec::new();
    let mut depth = 0usize;
    for edge in el.traverse() {
        match edge {
            Edge::Open(node) => match node.value() {
                Node::Element(el) if skipped(el.name()) => depth += 1,
                Node::Text(text) if depth == 0 => texts.push(&**text),
                _ => {}
            },
            Edge::Close(node) => {
                if let Node::Element(el) = node.value()
                    && skipped(el.name())
                {
                    depth -= 1;
                }
            }
        }
    }
    texts
}

/// The text of a heading or, without it, the `alt` of its images: a screen
/// reader reads that as its text.
fn heading(el: ElementRef) -> String {
    let text = text_of(el);
    if !text.is_empty() {
        return text;
    }
    let alts = el.select(&IMG).filter_map(|img| img.value().attr("alt"));
    clean(&alts.collect::<Vec<_>>().join(" "))
}

/// Text a visitor can read: everything in `<body>` except scripts, styles
/// and the like.
fn visible_text(body: ElementRef) -> String {
    clean(&texts_of(body, |tag| is_code(tag) || tag == "svg").join(" "))
}

/// Every link can say that its name is the whole page: only so many elements,
/// and so many characters of each, are read.
const LABELS_MAX: usize = 10;
const LABEL_MAX: usize = 300;

/// The text of a link and the other names it has. The first is what is
/// between its tags or, without that, the `alt` of its images: in an image
/// link, it plays the role of the text. The `<title>` of an SVG counts as text.
fn link_names(a: ElementRef, labels: &HashMap<&str, ElementRef>) -> (String, Vec<String>) {
    let mut text = clean(&texts_of(a, is_code).concat());
    let mut others = Vec::new();
    for alt in a.select(&IMG).filter_map(|img| img.value().attr("alt")) {
        if text.is_empty() {
            text = clean(alt);
        } else {
            add_name(&mut others, &text, clean(alt));
        }
    }
    let attr = |name| a.value().attr(name).map(clean).unwrap_or_default();
    let labelled_by: Vec<String> = attr("aria-labelledby")
        .split_whitespace()
        .take(LABELS_MAX)
        .filter_map(|id| labels.get(id))
        .map(|el| el.text().flat_map(str::chars).take(LABEL_MAX).collect())
        .collect();
    for name in [
        clean(&labelled_by.join(" ")),
        attr("aria-label"),
        attr("title"),
    ] {
        add_name(&mut others, &text, name);
    }
    (text, others)
}

/// Cut `text` at every `separator` that is not inside `<…>` or quotes.
fn split_outside(text: &str, separator: char) -> Vec<&str> {
    let mut pieces = Vec::new();
    let (mut start, mut in_url, mut in_quotes, mut escaped) = (0, false, false, false);
    for (at, c) in text.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if in_quotes => escaped = true,
            '"' if !in_url => in_quotes = !in_quotes,
            '<' if !in_quotes => in_url = true,
            '>' if !in_quotes => in_url = false,
            _ if c == separator && !in_url && !in_quotes => {
                pieces.push(&text[start..at]);
                start = at + c.len_utf8();
            }
            _ => {}
        }
    }
    pieces.push(&text[start..]);
    pieces
}

/// What a `Link` header says of the page it comes with.
#[derive(Debug, Default, PartialEq)]
pub struct LinkHeader {
    pub hreflang: Vec<Hreflang>,
    pub canonical: Vec<String>,
}

/// Read a `Link` header, sent with `page_url`:
/// `<https://a.com/es>; rel="alternate"; hreflang="es", <…>; rel="canonical"`
pub fn link_header(value: &str, page_url: &Url) -> LinkHeader {
    let mut found = LinkHeader::default();
    for link in split_outside(value, ',') {
        let mut pieces = split_outside(link, ';').into_iter();
        let target = pieces.next().map(str::trim).and_then(|target| {
            let target = target.strip_prefix('<')?.strip_suffix('>')?;
            urls::resolve(page_url, target)
        });
        let Some(target) = target else {
            continue;
        };
        let (mut alternate, mut canonical, mut langs) = (false, false, Vec::new());
        for (name, value) in pieces.filter_map(|piece| piece.split_once('=')) {
            let value = value.trim().trim_matches('"');
            match name.trim().to_ascii_lowercase().as_str() {
                "rel" => {
                    let says = |wanted: &str| {
                        let mut rels = value.split_whitespace();
                        rels.any(|rel| rel.eq_ignore_ascii_case(wanted))
                    };
                    alternate |= says("alternate");
                    canonical |= says("canonical");
                }
                // The standard lets a link have several.
                "hreflang" => langs.push(value.trim().to_string()),
                _ => {}
            }
        }
        if canonical {
            found.canonical.push(target.to_string());
        }
        if alternate {
            found
                .hreflang
                .extend(langs.into_iter().map(|lang| Hreflang {
                    lang,
                    href: target.to_string(),
                }));
        }
    }
    found
}

/// Read the `content` of a meta refresh as browsers do: `5; url=/new`. Without
/// an address the page reloads. One to a fragment of the page itself is left
/// out: it only moves to that part of it.
fn meta_refresh(content: &str, base: &Url, page_url: &Url) -> Option<MetaRefresh> {
    let content = content.trim();
    let rest = content.trim_start_matches(|c: char| c.is_ascii_digit());
    let digits = &content[..content.len() - rest.len()];
    if digits.is_empty() && !rest.starts_with('.') {
        return None;
    }
    // More than fits in the number is, in any case, never.
    let seconds = match digits {
        "" => 0,
        digits => digits.parse().unwrap_or(u32::MAX),
    };
    let rest = rest.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
    if !rest.is_empty() && !rest.starts_with(|c: char| c == ';' || c == ',' || c.is_whitespace()) {
        return None;
    }
    let rest = rest.trim_start();
    let rest = rest.strip_prefix([';', ',']).unwrap_or(rest).trim_start();
    let named = rest
        .get(..3)
        .filter(|name| name.eq_ignore_ascii_case("url"))
        .and_then(|_| rest[3..].trim_start().strip_prefix('='))
        .map(str::trim_start);
    let address = named.unwrap_or(rest);
    let address = match address.chars().next() {
        Some(quote @ ('"' | '\'')) => address[1..].split(quote).next().unwrap_or_default(),
        _ => address,
    };
    let address = address.trim();
    let url = if address.is_empty() {
        page_url.clone()
    } else {
        urls::resolve(base, address)?
    };
    if address.contains('#') && url == *page_url {
        return None;
    }
    let url = url.into();
    Some(MetaRefresh { seconds, url })
}

/// The style sheets, scripts and fonts that a page asks for, once each. The
/// images are among its links.
fn loads(doc: &Html, base: &Url) -> Vec<Load> {
    let mut found = Vec::new();
    for el in doc.select(&LOADED).map(|el| el.value()) {
        let kind = if el.name() == "script" {
            // With another type it is data, or it waits for something, such as
            // the consent to cookies: browsers do not ask for it.
            let runs = match el.attr("type").map(str::trim) {
                None | Some("") => true,
                Some(kind) => {
                    let kind = kind.to_ascii_lowercase();
                    kind == "module" || kind.contains("javascript") || kind.contains("ecmascript")
                }
            };
            // The ones with `nomodule` are for very old browsers.
            (runs && el.attr("nomodule").is_none()).then_some(LoadKind::Script)
        } else {
            let is = |wanted: &str| {
                let rel = el.attr("rel").unwrap_or_default();
                rel.split_whitespace()
                    .any(|rel| rel.eq_ignore_ascii_case(wanted))
            };
            let preloaded = el.attr("as").unwrap_or_default().trim();
            match preloaded.to_ascii_lowercase().as_str() {
                _ if is("stylesheet") => Some(LoadKind::Stylesheet),
                _ if is("modulepreload") => Some(LoadKind::Script),
                "style" => Some(LoadKind::Stylesheet),
                "script" => Some(LoadKind::Script),
                "font" => Some(LoadKind::Font),
                _ => None,
            }
        };
        let address = el.attr("src").or(el.attr("href")).unwrap_or_default();
        if let (Some(kind), Some(url)) = (kind, urls::resolve(base, address)) {
            let url = url.into();
            found.push(Load { url, kind });
        }
    }
    for style in doc.select(&STYLE) {
        found.extend(css::loads(&style.text().collect::<String>(), base));
    }
    let mut seen = HashSet::new();
    found.retain(|load: &Load| seen.insert(load.url.clone()));
    found
}

/// Parse `html`, fetched from `page_url`.
pub fn parse(html: &str, page_url: &Url) -> HtmlData {
    let doc = Html::parse_document(html);
    let mut data = HtmlData::default();

    // Relative URLs resolve against <base href> when there is one.
    let base = doc
        .select(&BASE)
        .next()
        .and_then(|el| el.value().attr("href"))
        .and_then(|href| page_url.join(href.trim()).ok())
        .filter(|url| matches!(url.scheme(), "http" | "https"))
        .unwrap_or_else(|| page_url.clone());

    let titles: Vec<String> = doc.select(&TITLE).map(text_of).collect();
    data.title_count = titles.len();
    data.title = titles.into_iter().find(|t| !t.is_empty());

    let descriptions: Vec<String> = doc
        .select(&DESCRIPTION)
        .map(|el| clean(el.value().attr("content").unwrap_or_default()))
        .collect();
    data.description_count = descriptions.len();
    data.description = descriptions.into_iter().find(|d| !d.is_empty());

    let robots: Vec<String> = doc
        .select(&ROBOTS)
        .filter_map(|el| el.value().attr("content"))
        .map(clean)
        .filter(|c| !c.is_empty())
        .collect();
    data.meta_robots = non_empty(robots.join(", "));

    let canonicals: Vec<String> = doc
        .select(&CANONICAL)
        .filter_map(|el| el.value().attr("href"))
        .filter_map(|href| urls::resolve(&base, href))
        .map(String::from)
        .collect();
    data.canonical_count = canonicals.len();
    data.canonical = canonicals.into_iter().next();

    // The first one that can be understood is the one that counts.
    data.meta_refresh = doc
        .select(&REFRESH)
        .filter_map(|el| el.value().attr("content"))
        .find_map(|content| meta_refresh(content, &base, page_url));

    data.hreflang = doc
        .select(&HREFLANG)
        .filter_map(|el| {
            let lang = el.value().attr("hreflang")?.trim().to_string();
            let href = urls::resolve(&base, el.value().attr("href")?)?;
            Some(Hreflang {
                lang,
                href: href.into(),
            })
        })
        .collect();

    data.lang = doc
        .select(&HTML)
        .next()
        .and_then(|el| el.value().attr("lang"))
        .map(|lang| lang.trim().to_string())
        .filter(|lang| !lang.is_empty());
    data.has_viewport = doc.select(&VIEWPORT).next().is_some();
    data.has_open_graph = doc.select(&OPEN_GRAPH).next().is_some();

    let blocks: Vec<String> = doc.select(&JSON_LD).map(|el| el.text().collect()).collect();
    let json_ld = json_ld::read(&blocks, &base);
    data.json_ld_count = blocks.len();
    data.json_ld_types = json_ld.types;
    data.json_ld_invalid = json_ld.invalid;
    data.json_ld_unchecked = json_ld.unchecked;
    data.json_ld_items = json_ld.items;

    data.h1 = doc
        .select(&H1)
        .map(heading)
        .filter(|t| !t.is_empty())
        .collect();
    data.h2_count = doc.select(&H2).count();

    let text = doc
        .select(&BODY)
        .next()
        .map(visible_text)
        .unwrap_or_default();
    data.word_count = text.split_whitespace().count();
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    data.content_hash = format!("{:016x}", hasher.finish());
    if let Some(body) = doc.select(&BODY).next() {
        (data.main_text, data.not_found) = main_text::read(body);
    }

    // The elements that name others: hardly any page has them.
    let mut labels: HashMap<&str, ElementRef> = HashMap::new();
    if doc.select(&LABELLED).next().is_some() {
        for el in doc.select(&WITH_ID) {
            // Repeated, the first one counts.
            labels
                .entry(el.value().id().unwrap_or_default())
                .or_insert(el);
        }
    }
    for a in doc.select(&ANCHOR) {
        let el = a.value();
        let Some(url) = el.attr("href").and_then(|href| urls::resolve(&base, href)) else {
            continue;
        };
        let (text, other_texts) = link_names(a, &labels);
        let nofollow = el.attr("rel").is_some_and(|rel| {
            rel.split_whitespace()
                .any(|r| r.eq_ignore_ascii_case("nofollow"))
        });
        data.links.push(Link {
            url: url.into(),
            kind: LinkKind::Anchor,
            text,
            other_texts,
            nofollow,
        });
    }

    for img in doc.select(&IMG) {
        let el = img.value();
        data.image_count += 1;
        // alt="" is fine (decorative image); a missing attribute is not.
        if el.attr("alt").is_none() {
            data.images_missing_alt += 1;
        }
        if let Some(url) = el.attr("src").and_then(|src| urls::resolve(&base, src)) {
            data.links.push(Link {
                url: url.into(),
                kind: LinkKind::Image,
                text: clean(el.attr("alt").unwrap_or_default()),
                other_texts: Vec::new(),
                nofollow: false,
            });
        }
    }

    data.loads = loads(&doc, &base);

    if page_url.scheme() == "https" {
        data.mixed_content = doc
            .select(&SUBRESOURCE)
            .filter_map(|el| el.value().attr("src").or_else(|| el.value().attr("href")))
            .filter(|src| {
                src.trim_start()
                    .get(..7)
                    .is_some_and(|scheme| scheme.eq_ignore_ascii_case("http://"))
            })
            .count();
    }

    data
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r##"<!doctype html>
<html lang="es">
<head>
  <title>  Zapatos de
    montaña </title>
  <meta name="Description" content="Los mejores zapatos.">
  <meta name="robots" content="noindex, follow">
  <meta name="viewport" content="width=device-width">
  <meta property="og:title" content="Zapatos">
  <link rel="canonical" href="/zapatos">
  <link rel="alternate" hreflang="en" href="https://shop.test/en/shoes">
  <script type="application/ld+json">{"@type":"Product"}</script>
</head>
<body>
  <h1>Zapatos <em>de montaña</em></h1>
  <h1></h1>
  <h2>Uno</h2><h2>Dos</h2>
  <p>Texto visible aquí.</p>
  <script>var oculto = "no cuenta";</script>
  <style>.x { color: red }</style>
  <a href="/botas#tallas">Botas</a>
  <a href="https://otra.test/" rel="noopener NOFOLLOW">Fuera</a>
  <a href="mailto:hola@shop.test">Correo</a>
  <a href="#arriba">Arriba</a>
  <a href="/logo"><img src="/logo.png" alt="Inicio"></a>
  <img src="http://cdn.test/foto.jpg">
  <img src="data:image/gif;base64,R0lG" alt="">
</body>
</html>"##;

    fn parsed() -> HtmlData {
        parse(
            PAGE,
            &Url::parse("https://shop.test/zapatos?color=rojo").unwrap(),
        )
    }

    #[test]
    fn meta_refresh_as_browsers_read_it() {
        let url = Url::parse("https://a.com/dir/old").unwrap();
        let read = |head: &str| {
            let html = format!("<html><head>{head}</head><body>Hi</body></html>");
            let found = parse(&html, &url).meta_refresh;
            found.map(|found| (found.seconds, found.url))
        };
        for (content, seconds, to) in [
            ("0; url=/new", 0, "https://a.com/new"),
            ("5;URL='new#top'", 5, "https://a.com/dir/new"),
            ("0;url=&quot;https://b.com/x&quot; ", 0, "https://b.com/x"),
            (" 3 , Url = /new", 3, "https://a.com/new"),
            ("0 /new", 0, "https://a.com/new"),
            ("0;/new", 0, "https://a.com/new"),
            ("0;urls/x", 0, "https://a.com/dir/urls/x"),
            ("1.5; url=/new", 1, "https://a.com/new"),
            (".5; url=/new", 0, "https://a.com/new"),
            ("99999999999; url=/new", u32::MAX, "https://a.com/new"),
            // It reloads.
            ("30", 30, "https://a.com/dir/old"),
            ("30;", 30, "https://a.com/dir/old"),
            ("30; url=", 30, "https://a.com/dir/old"),
            ("30; url=old", 30, "https://a.com/dir/old"),
        ] {
            let head = format!(r#"<meta http-equiv="Refresh" content="{content}">"#);
            assert_eq!(read(&head), Some((seconds, to.into())), "{content}");
        }
        for ignored in [
            "",
            "url=/new",
            "-1; url=/new",
            "5x; url=/new",
            "0; url=javascript:x()",
            "0; url=#top",
            "0; url=old#top",
        ] {
            let head = format!(r#"<meta http-equiv="refresh" content="{ignored}">"#);
            assert_eq!(read(&head), None, "{ignored}");
        }
        let tag = |content: &str| format!(r#"<meta http-equiv="refresh" content="{content}">"#);
        // The first one that is valid, and relative to the base.
        let several = tag("x") + &tag("0; url=/first") + &tag("0; url=/second");
        assert_eq!(read(&several), Some((0, "https://a.com/first".into())));
        let based = r#"<base href="https://a.com/en/">"#.to_string() + &tag("0; url=home");
        assert_eq!(read(&based), Some((0, "https://a.com/en/home".into())));
        // For browsers without JavaScript, which are not the ones that matter.
        let no_script = format!("<noscript>{}</noscript>", tag("0; url=/no-js"));
        assert_eq!(read(&no_script), None);
    }

    #[test]
    fn head_fields() {
        let d = parsed();
        assert_eq!(d.title.as_deref(), Some("Zapatos de montaña"));
        assert_eq!(d.title_count, 1);
        assert_eq!(d.description.as_deref(), Some("Los mejores zapatos."));
        assert_eq!(d.meta_robots.as_deref(), Some("noindex, follow"));
        assert_eq!(d.canonical.as_deref(), Some("https://shop.test/zapatos"));
        assert_eq!(d.lang.as_deref(), Some("es"));
        assert!(d.has_viewport);
        assert!(d.has_open_graph);
        assert_eq!(d.json_ld_count, 1);
        assert_eq!(d.json_ld_types, ["Product"]);
        assert_eq!(d.hreflang.len(), 1);
        assert_eq!(d.hreflang[0].lang, "en");
    }

    #[test]
    fn headings_and_text() {
        let d = parsed();
        assert_eq!(d.h1, vec!["Zapatos de montaña"]);
        assert_eq!(d.h2_count, 2);
        // "Zapatos de montaña" + "Uno" "Dos" + "Texto visible aquí." + link texts
        assert_eq!(d.word_count, 12);
    }

    #[test]
    fn a_heading_can_be_an_image() {
        for (h1, read) in [
            (
                r#"<h1><img src="/logo.png" alt=" The  shop "></h1>"#,
                "The shop",
            ),
            (
                r#"<h1><a href="/"><img alt=""><img alt="Shop"></a></h1>"#,
                "Shop",
            ),
            (r#"<h1><img alt="Logo"> Red shoes</h1>"#, "Red shoes"),
            (r#"<h1><img src="/logo.png" alt=""></h1>"#, ""),
            (r#"<h1><img src="/logo.png"></h1>"#, ""),
        ] {
            let page = parse(h1, &Url::parse("https://shop.test/").unwrap());
            assert_eq!(page.h1.concat(), read, "{h1}");
        }
    }

    #[test]
    fn links_and_images() {
        let d = parsed();
        let anchors: Vec<_> = d
            .links
            .iter()
            .filter(|l| l.kind == LinkKind::Anchor)
            .collect();
        let urls: Vec<_> = anchors.iter().map(|l| l.url.as_str()).collect();
        assert_eq!(
            urls,
            vec![
                "https://shop.test/botas",
                "https://otra.test/",
                "https://shop.test/logo"
            ]
        );
        assert!(!anchors[0].nofollow);
        assert!(anchors[1].nofollow);
        assert_eq!(anchors[2].text, "Inicio");

        let images: Vec<_> = d
            .links
            .iter()
            .filter(|l| l.kind == LinkKind::Image)
            .collect();
        assert_eq!(images.len(), 2);
        assert_eq!(d.image_count, 3);
        assert_eq!(d.images_missing_alt, 1);
        assert_eq!(d.mixed_content, 1);
    }

    #[test]
    fn what_a_link_is_called() {
        let names = |link: &str| {
            let html = format!(r#"<p id="a">All the</p><p id="b">shoes</p>{link}"#);
            let link = parse(&html, &Url::parse("https://shop.test/").unwrap())
                .links
                .into_iter()
                .find(|link| link.kind == LinkKind::Anchor)
                .unwrap();
            (link.text, link.other_texts.join(" | "))
        };
        for (link, text, others) in [
            (r#"<a href="/x">Shoes</a>"#, "Shoes", ""),
            (r#"<a href="/x"> <i></i> </a>"#, "", ""),
            (r#"<a href="/x"><img alt=""></a>"#, "", ""),
            (r#"<a href="/x"><img alt="Shoes"></a>"#, "Shoes", ""),
            // The first image is an ornament.
            (
                r#"<a href="/x"><img alt=""><img alt="Shoes"></a>"#,
                "Shoes",
                "",
            ),
            (
                r#"<a href="/x"><img alt="Red shoes">More</a>"#,
                "More",
                "Red shoes",
            ),
            (
                r#"<a href="/x" aria-label="Shoes" title="Shoes"></a>"#,
                "",
                "Shoes",
            ),
            (
                r#"<a href="/x" aria-labelledby="a b none"></a>"#,
                "",
                "All the shoes",
            ),
            (r#"<a href="/x" title="Shoes">Shoes</a>"#, "Shoes", ""),
            (
                r#"<a href="/x"><svg><title>Shoes</title></svg></a>"#,
                "Shoes",
                "",
            ),
            // Code inside a link is not its text.
            (
                r#"<a href="/x"><svg><style>.a{fill:#fff}</style></svg></a>"#,
                "",
                "",
            ),
            (
                r#"<a href="/x"><noscript><img src="/x.png"></noscript></a>"#,
                "",
                "",
            ),
        ] {
            assert_eq!(names(link), (text.into(), others.into()), "{link}");
        }
    }

    #[test]
    fn a_link_cannot_be_called_the_whole_page() {
        let link = format!(
            r#"<a href="/x" aria-labelledby="{}"></a>"#,
            "all ".repeat(50)
        );
        let html = format!(r#"<div id="all">{}{link}</div>"#, "word ".repeat(10_000));
        let parsed = parse(&html, &Url::parse("https://shop.test/").unwrap());
        let name = &parsed.links[0].other_texts[0];
        assert!(name.starts_with("word word") && name.len() <= LABELS_MAX * (LABEL_MAX + 1));
    }

    #[test]
    fn base_href_changes_resolution() {
        let html = r#"<html><head><base href="https://cdn.test/assets/"></head>
            <body><a href="doc.html">Doc</a></body></html>"#;
        let d = parse(html, &Url::parse("https://shop.test/").unwrap());
        assert_eq!(d.links[0].url, "https://cdn.test/assets/doc.html");
    }

    #[test]
    fn missing_everything() {
        let d = parse("<p>hola</p>", &Url::parse("https://shop.test/").unwrap());
        assert_eq!(d.title, None);
        assert_eq!(d.title_count, 0);
        assert_eq!(d.description, None);
        assert_eq!(d.canonical, None);
        assert!(d.h1.is_empty());
        assert_eq!(d.word_count, 1);
    }

    #[test]
    fn hreflang_in_the_link_header() {
        let read = |value: &str| -> Vec<(String, String)> {
            link_header(value, &Url::parse("https://shop.test/a/guide.pdf").unwrap())
                .hreflang
                .into_iter()
                .map(|found| (found.lang, found.href))
                .collect()
        };
        let pair = |lang: &str, href: &str| (lang.to_string(), href.to_string());
        assert_eq!(
            read(
                "<https://shop.test/a,b;c.pdf>; rel=\"alternate\"; hreflang=\"es\", \
                 </en.pdf>;REL=Alternate;HrefLang=en-GB, \
                 <https://shop.test/x>; rel=\"nofollow alternate\"; title=\"a, \\\"b\\\"; c\"; \
                 hreflang=x-default"
            ),
            vec![
                pair("es", "https://shop.test/a,b;c.pdf"),
                pair("en-GB", "https://shop.test/en.pdf"),
                pair("x-default", "https://shop.test/x"),
            ]
        );
        assert_eq!(
            read("<https://shop.test/de>; rel=alternate; hreflang=de; hreflang=de-AT"),
            vec![
                pair("de", "https://shop.test/de"),
                pair("de-AT", "https://shop.test/de"),
            ]
        );
        // Other links, and things that are not a link.
        for other in [
            "",
            ",;,<",
            "</style.css>; rel=preload; as=style",
            "</a.pdf>; rel=\"canonical\"",
            "</feed>; rel=alternate; type=\"application/rss+xml\"",
            "</es>; hreflang=es",
            "https://shop.test/es; rel=alternate; hreflang=es",
            "<javascript:alert(1)>; rel=alternate; hreflang=es",
            "<https://shop.test/es>; rel=\"alternate; hreflang=es",
        ] {
            assert_eq!(read(other), vec![], "{other}");
        }
    }

    #[test]
    fn canonical_in_the_link_header() {
        let read = |value: &str| {
            link_header(value, &Url::parse("https://shop.test/a/guide.pdf").unwrap()).canonical
        };
        assert_eq!(
            read(
                "</style.css>; rel=preload; as=style, <https://shop.test/guide>; rel=\"canonical\", \
                 <https://shop.test/es>; rel=alternate; hreflang=es"
            ),
            ["https://shop.test/guide"]
        );
        assert_eq!(
            read("<guide.html#top>; REL=Canonical, </b>; rel=\"canonical nofollow\""),
            ["https://shop.test/a/guide.html", "https://shop.test/b"]
        );
        for other in [
            "",
            "https://shop.test/x; rel=canonical",
            "<javascript:alert(1)>; rel=canonical",
            "</x>; rel=\"not-canonical\"",
            "</x>; title=\"rel=canonical\"",
        ] {
            assert_eq!(read(other), Vec::<String>::new(), "{other}");
        }
    }

    #[test]
    fn files_a_page_loads() {
        let html = r#"<html><head><base href="/assets/">
            <link rel="stylesheet" href="main.css?v=2"><link rel="StyleSheet" href="main.css?v=2">
            <link rel="preload" as="font" href="/a.woff2" crossorigin>
            <link rel="preload" as="style" href="late.css">
            <link rel="preload" as="image" href="/hero.jpg">
            <link rel="modulepreload" href="chunk.js"><link rel="icon" href="/favicon.ico">
            <style>@import "more.css"; @font-face { src: url(/b.woff2) }</style>
            </head><body>
            <script src="main.js"></script><script type="module" src="https://cdn.test/m.js"></script>
            <script type="text/javascript" src="old.js"></script>
            <script type="text/plain" src="after-consent.js"></script>
            <script src="data:text/javascript,1"></script><script>inline()</script>
            <script nomodule src="very-old.js"></script><script src=""></script>
            <!-- <script src="commented.js"></script> -->
            </body></html>"#;
        let found = parse(html, &Url::parse("https://shop.test/x/y").unwrap()).loads;
        let mut found: Vec<_> = found
            .iter()
            .map(|load| (load.kind, load.url.trim_start_matches("https://shop.test")))
            .collect();
        found.sort_unstable();
        use LoadKind::*;
        assert_eq!(
            found,
            [
                (Stylesheet, "/assets/late.css"),
                (Stylesheet, "/assets/main.css?v=2"),
                (Stylesheet, "/assets/more.css"),
                (Script, "/assets/chunk.js"),
                (Script, "/assets/main.js"),
                (Script, "/assets/old.js"),
                (Script, "https://cdn.test/m.js"),
                (Font, "/a.woff2"),
                (Font, "/b.woff2"),
            ]
        );
    }

    #[test]
    fn decode_uses_header_then_meta_then_utf8() {
        let latin1 = b"<title>Espa\xf1a</title>";
        assert!(decode(latin1, Some("text/html; charset=ISO-8859-1")).contains("España"));

        let with_meta = b"<meta charset=\"windows-1252\"><title>Espa\xf1a</title>";
        assert!(decode(with_meta, Some("text/html")).contains("España"));

        let utf8 = "<title>España</title>".as_bytes();
        assert!(decode(utf8, None).contains("España"));
    }
}
