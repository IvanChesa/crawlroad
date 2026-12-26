//! XML sitemaps (and sitemap indexes, gzipped or not).

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Read;
use std::sync::LazyLock;

use flate2::read::GzDecoder;
use regex::{Captures, Regex};
use reqwest::Client;
use url::Url;

use crate::config::Config;
use crate::model::{Hreflang, SitemapFile};
use crate::urls::{self, Scope};

/// Sitemap files read in one crawl, at most.
pub(crate) const MAX_FILES: usize = 200;
/// Size limit for one (decompressed) sitemap file. The protocol says 50 MB.
const MAX_BYTES: u64 = 60 * 1024 * 1024;

// `<loc>` only: `<image:loc>`, `<video:player_loc>` and friends are not pages.
// `<xhtml:link>`, with any prefix, and where each entry starts and ends.
static TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)<loc\s*>(?<loc>.*?)</loc\s*>|<(?:[\w.-]+:)?link\s(?<link>(?:[^>"']|"[^"]*"|'[^']*')*)>|</?url\s*>"#,
    )
    .expect("valid regex")
});

static ATTRIBUTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)([\w:.-]+)\s*=\s*(?:"([^"]*)"|'([^']*)')"#).expect("valid regex")
});

#[derive(Debug, PartialEq)]
pub struct SitemapDoc {
    /// A sitemap index lists other sitemaps instead of pages.
    pub is_index: bool,
    pub locs: Vec<String>,
    /// The hreflang annotations of each entry, with its position in `locs`.
    pub hreflang: Vec<(usize, Hreflang)>,
}

fn unescape(raw: &str) -> String {
    let raw = raw.trim();
    let raw = raw
        .strip_prefix("<![CDATA[")
        .and_then(|rest| rest.strip_suffix("]]>"))
        .map(str::trim)
        .unwrap_or(raw);
    raw.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// The annotation in the attributes of a `<xhtml:link>`; `None` when it is for
/// something else, such as the mobile version of the page.
fn annotation(attributes: &str) -> Option<Hreflang> {
    let value = |name: &str| {
        ATTRIBUTE
            .captures_iter(attributes)
            .find(|caps| caps[1].eq_ignore_ascii_case(name))
            .and_then(|caps| caps.get(2).or(caps.get(3)))
            .map(|value| unescape(value.as_str()))
    };
    value("rel")?
        .split_whitespace()
        .any(|rel| rel.eq_ignore_ascii_case("alternate"))
        .then_some(())?;
    Some(Hreflang {
        lang: value("hreflang")?,
        href: value("href")?,
    })
}

/// Parse the body of a sitemap. Accepts XML, gzipped XML and plain text
/// (one URL per line).
pub fn parse(bytes: &[u8]) -> SitemapDoc {
    let mut inflated = Vec::new();
    let bytes = if bytes.starts_with(&[0x1f, 0x8b]) {
        // Errors leave whatever was decoded so far, which is what we want.
        let _ = GzDecoder::new(bytes)
            .take(MAX_BYTES)
            .read_to_end(&mut inflated);
        &inflated[..]
    } else {
        bytes
    };
    let text = String::from_utf8_lossy(bytes);

    if !text.contains('<') {
        let locs = text
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("http://") || line.starts_with("https://"))
            .map(String::from)
            .collect();
        return SitemapDoc {
            is_index: false,
            locs,
            hreflang: Vec::new(),
        };
    }

    let mut locs = Vec::new();
    let mut hreflang = Vec::new();
    // The links of an entry can come before its address.
    let mut entry: (Option<usize>, Vec<Hreflang>) = (None, Vec::new());
    let mut finish = |(at, links): (Option<usize>, Vec<Hreflang>)| {
        if let Some(at) = at {
            hreflang.extend(links.into_iter().map(|link| (at, link)));
        }
    };
    let part = |caps: &Captures, name| caps.name(name).map(|part| part.as_str().to_string());
    for caps in TAG.captures_iter(&text) {
        if let Some(loc) = part(&caps, "loc") {
            let loc = unescape(&loc);
            if !loc.is_empty() {
                entry.0 = Some(locs.len());
                locs.push(loc);
            }
        } else if let Some(link) = part(&caps, "link") {
            entry.1.extend(annotation(&link));
        } else {
            finish(std::mem::take(&mut entry));
        }
    }
    finish(entry);
    SitemapDoc {
        is_index: text.contains("<sitemapindex"),
        locs,
        hreflang,
    }
}

/// What the sitemaps of a site say.
#[derive(Debug, Default)]
pub struct Sitemaps {
    pub files: Vec<SitemapFile>,
    /// The distinct in-scope page URLs they list, normalised, in order of
    /// appearance.
    pub pages: Vec<String>,
    /// The hreflang annotations of those pages.
    pub hreflang: HashMap<String, Vec<Hreflang>>,
}

/// Fetch `start` and every sitemap it points to.
pub async fn collect(client: &Client, start: Vec<Url>, scope: &Scope, cfg: &Config) -> Sitemaps {
    let mut files = Vec::new();
    let mut pages = Vec::new();
    let mut hreflang: HashMap<String, Vec<Hreflang>> = HashMap::new();
    let mut seen_pages = HashSet::new();
    let mut seen_files: HashSet<String> = start.iter().map(|u| u.to_string()).collect();
    let mut queue: VecDeque<Url> = start.into();

    while let Some(url) = queue.pop_front() {
        if files.len() >= MAX_FILES {
            break;
        }
        let mut file = SitemapFile {
            url: url.to_string(),
            status: None,
            is_index: false,
            entries: 0,
            error: None,
        };
        match fetch(client, cfg.authorized(url)).await {
            Err(error) => file.error = Some(error),
            Ok((status, body)) => {
                file.status = Some(status);
                if status == 200 {
                    let doc = parse(&body);
                    file.is_index = doc.is_index;
                    file.entries = doc.locs.len();
                    if !doc.is_index {
                        for (at, found) in doc.hreflang {
                            let page = Url::parse(&doc.locs[at]).map(urls::normalize);
                            let Some(page) = page.ok().filter(|page| scope.contains(page)) else {
                                continue;
                            };
                            let Some(href) = urls::resolve(&page, &found.href) else {
                                continue;
                            };
                            let found = Hreflang {
                                lang: found.lang,
                                href: href.into(),
                            };
                            hreflang.entry(page.into()).or_default().push(found);
                        }
                    }
                    for loc in doc.locs {
                        let Ok(loc) = Url::parse(&loc).map(urls::normalize) else {
                            continue;
                        };
                        if doc.is_index {
                            if seen_files.insert(loc.to_string()) {
                                queue.push_back(loc);
                            }
                        } else if scope.contains(&loc) && seen_pages.insert(loc.to_string()) {
                            pages.push(loc.into());
                        }
                    }
                }
            }
        }
        files.push(file);
    }

    // A page can be in several sitemaps.
    for found in hreflang.values_mut() {
        let mut seen = HashSet::new();
        found.retain(|found| seen.insert(found.clone()));
    }

    Sitemaps {
        files,
        pages,
        hreflang,
    }
}

async fn fetch(client: &Client, url: Url) -> Result<(u16, Vec<u8>), String> {
    let mut response = client
        .get(url)
        .send()
        .await
        .map_err(|e| crate::crawler::describe_error(&e))?;
    let status = response.status().as_u16();
    let mut body = Vec::new();
    if status == 200 {
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|e| crate::crawler::describe_error(&e))?
        {
            body.extend_from_slice(&chunk);
            if body.len() as u64 > MAX_BYTES {
                break;
            }
        }
    }
    Ok((status, body))
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    const URLSET: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"
        xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">
  <url>
    <loc>https://a.com/</loc>
    <image:image><image:loc>https://a.com/foto.jpg</image:loc></image:image>
  </url>
  <url><loc>
    https://a.com/buscar?q=1&amp;p=2
  </loc><lastmod>2026-01-01</lastmod></url>
  <url><loc><![CDATA[https://a.com/cdata]]></loc></url>
</urlset>"#;

    #[test]
    fn urlset() {
        let doc = parse(URLSET.as_bytes());
        assert!(!doc.is_index);
        assert_eq!(
            doc.locs,
            vec![
                "https://a.com/",
                "https://a.com/buscar?q=1&p=2",
                "https://a.com/cdata"
            ]
        );
    }

    #[test]
    fn hreflang_of_each_entry() {
        let xml = r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"
              xmlns:xhtml="http://www.w3.org/1999/xhtml">
          <url>
            <loc>https://a.com/en</loc>
            <xhtml:link rel="alternate" hreflang="en" href="https://a.com/en"/>
            <xhtml:link href='https://a.com/es?a=1&amp;b=2>' hreflang='es'
                        rel='alternate' ></xhtml:link>
            <xhtml:link rel="alternate" media="only screen" href="https://m.a.com/en"/>
          </url>
          <url><loc>https://a.com/none</loc></url>
          <url>
            <x:link rel="alternate" hreflang="x-default" href="https://a.com/"/>
            <loc>https://a.com/es</loc>
          </url>
          <url><xhtml:link rel="alternate" hreflang="fr" href="https://a.com/fr"/></url>
        </urlset>"#;
        let doc = parse(xml.as_bytes());
        assert_eq!(
            doc.locs,
            vec!["https://a.com/en", "https://a.com/none", "https://a.com/es"]
        );
        let found = |at: usize, lang: &str, href: &str| {
            let (lang, href) = (lang.to_string(), href.to_string());
            (at, Hreflang { lang, href })
        };
        assert_eq!(
            doc.hreflang,
            vec![
                found(0, "en", "https://a.com/en"),
                found(0, "es", "https://a.com/es?a=1&b=2>"),
                found(2, "x-default", "https://a.com/"),
            ]
        );
    }

    #[test]
    fn index() {
        let xml = "<sitemapindex><sitemap><loc>https://a.com/s1.xml</loc></sitemap>\
                   <sitemap><loc>https://a.com/s2.xml.gz</loc></sitemap></sitemapindex>";
        let doc = parse(xml.as_bytes());
        assert!(doc.is_index);
        assert_eq!(doc.locs.len(), 2);
    }

    #[test]
    fn gzip() {
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(URLSET.as_bytes()).unwrap();
        let doc = parse(&encoder.finish().unwrap());
        assert_eq!(doc.locs.len(), 3);
    }

    #[test]
    fn plain_text() {
        let doc = parse(b"https://a.com/\n\n  https://a.com/b  \nnot a url\n");
        assert_eq!(doc.locs, vec!["https://a.com/", "https://a.com/b"]);
    }
}
