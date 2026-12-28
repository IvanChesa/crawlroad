//! `--save-sitemap`: a sitemap made from the crawl, following the protocol of
//! <https://www.sitemaps.org/protocol.html>.
//!
//! It says which URLs there are and nothing else. `lastmod`, `changefreq` and
//! `priority` are not things that a crawl knows, and a made-up date is worse
//! than none: search engines stop believing the rest.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use url::Url;

use crate::config::Mode;
use crate::model::{CrawlResult, Page};
use crate::whole_file::{Batch, write};
use crate::{BRAND, REPOSITORY};

/// The limits of the protocol for one file.
const URLS_MAX: usize = 50_000;
const BYTES_MAX: usize = 50 * 1024 * 1024;
/// A URL has to be shorter than this.
const URL_CHARS_MAX: usize = 2_048;

const INDEX: &str = "sitemapindex";
const URL_SET: &str = "urlset";

/// What was written, to tell it.
#[derive(Debug, PartialEq)]
pub(super) struct Saved {
    pub urls: usize,
    /// The files that the index names, when one was not enough.
    pub parts: Vec<PathBuf>,
    /// Where the index says that the parts are.
    pub origin: String,
    /// Pages of other origins, which cannot be in this sitemap.
    pub elsewhere: usize,
    /// Pages with a URL that is too long.
    pub too_long: usize,
    /// URLs of the site that gave no answer, a 5xx or one that cannot be read.
    /// They may be pages that should be there.
    pub failed: usize,
    pub ignored_robots: bool,
}

/// Whether a sitemap can be written to `path`: better to know it before the
/// crawl than after.
pub fn check_path(path: &Path) -> Result<()> {
    let folder = match path.parent() {
        Some(folder) if folder != Path::new("") => folder,
        _ => Path::new("."),
    };
    if path.is_dir() || path.file_name().is_none() {
        bail!(
            "--save-sitemap needs a file, and {} is a folder",
            path.display()
        );
    }
    if !folder.is_dir() {
        bail!(
            "--save-sitemap: the folder {} does not exist",
            folder.display()
        );
    }
    Ok(())
}

pub(super) fn save(path: &Path, crawl: &CrawlResult) -> Result<Saved> {
    save_within(path, crawl, URLS_MAX, BYTES_MAX)
}

fn save_within(
    path: &Path,
    crawl: &CrawlResult,
    urls_max: usize,
    bytes_max: usize,
) -> Result<Saved> {
    if crawl.truncated {
        bail!(
            "the sitemap was not written: the crawl stopped at its limit of {} URLs, and the \
             pages it did not reach would be missing. Raise --max-pages",
            crawl.settings.max_pages
        );
    }
    if crawl.interrupted {
        bail!(
            "the sitemap was not written: the crawl was interrupted, and the pages it did not \
             reach would be missing"
        );
    }

    let (urls, mut saved) = choose(crawl)?;
    let origin = saved.origin.clone();

    let mut files = split(&urls, urls_max, bytes_max);
    if files.len() == 1 {
        write(path, &files.remove(0))?;
        return Ok(saved);
    }
    let names: Vec<String> = (1..=files.len()).map(|n| part_name(path, n)).collect();
    saved.parts = names.iter().map(|name| path.with_file_name(name)).collect();
    // Nobody asked for these files by name: they only take the place of others
    // like them.
    for part in &saved.parts {
        if !is_ours(part)? {
            bail!(
                "the sitemap was not written: it needs several files, and {} is there already \
                 and was not made by {BRAND}. Move it, or choose another name",
                part.display()
            );
        }
    }
    let mut batch = Batch::default();
    for (part, text) in saved.parts.iter().zip(&files) {
        batch.write(part, |out| Ok(out.write_all(text.as_bytes())?))?;
    }
    batch.finish()?;
    let mut base = Url::parse(&origin).context("the start URL has no origin")?;
    let places = names.iter().map(|name| {
        base.set_path(name);
        entry("sitemap", base.as_str())
    });
    let places: String = places.collect();
    // It goes last: until then nothing names the parts.
    write(path, &document(INDEX, &places))?;
    Ok(saved)
}

/// The sitemap of a kept crawl, if it can have one and it fits in one file.
pub fn one_file(crawl: &CrawlResult) -> Result<String> {
    let settings = &crawl.settings;
    let is_whole = !crawl.truncated && !crawl.interrupted && settings.max_depth.is_none();
    if !is_whole || settings.mode != Mode::Site {
        bail!("this crawl did not look at the whole site, and pages would be missing");
    }
    let (urls, _) = choose(crawl)?;
    let mut files = split(&urls, URLS_MAX, BYTES_MAX);
    if files.len() > 1 {
        bail!("it needs several files: use --save-sitemap");
    }
    Ok(files.remove(0))
}

/// The URLs that go in it, in order, and what is told of the others.
fn choose(crawl: &CrawlResult) -> Result<(Vec<&str>, Saved)> {
    let origin = origin(crawl);
    let mut saved = Saved {
        urls: 0,
        parts: Vec::new(),
        origin: origin.clone(),
        elsewhere: 0,
        too_long: 0,
        failed: 0,
        ignored_robots: !crawl.settings.respect_robots,
    };
    let mut urls: Vec<&str> = Vec::new();
    for page in crawl.pages.iter().filter(|page| page.internal) {
        if belongs(page) {
            if !is_on(&page.url, &origin) {
                saved.elsewhere += 1;
            } else if page.url.chars().count() >= URL_CHARS_MAX {
                saved.too_long += 1;
            } else {
                urls.push(&page.url);
            }
        } else if !page.blocked_by_robots
            && (page.status.is_none_or(|status| status >= 500) || page.is_unreadable())
            && page.loaded.is_none()
        {
            saved.failed += 1;
        }
    }
    if urls.is_empty() {
        bail!(
            "the sitemap was not written: the crawl found no page on {origin} that answers 200 \
             and can be indexed"
        );
    }
    urls.sort_unstable();
    saved.urls = urls.len();
    Ok((urls, saved))
}

/// A page that a sitemap should have.
fn belongs(page: &Page) -> bool {
    page.status == Some(200) && page.html.is_some() && page.indexability().0
}

/// The origin that the sitemap is for: the one of the start URL or, if it
/// redirects, the one of where it leads.
fn origin(crawl: &CrawlResult) -> String {
    let of = |url: &str| Url::parse(url).map(|url| url.origin().ascii_serialization());
    let find = |url: &str| crawl.pages.iter().find(|page| page.url == url);
    let mut url = crawl.seed.as_str();
    for _ in 0..20 {
        match find(url).and_then(|page| page.redirect_to.as_deref()) {
            Some(next) => url = next,
            None => break,
        }
    }
    let last = if find(url).is_some_and(|page| page.internal) {
        url
    } else {
        &crawl.seed
    };
    of(last).unwrap_or_default()
}

fn is_on(url: &str, origin: &str) -> bool {
    url.strip_prefix(origin)
        .is_some_and(|rest| rest.starts_with('/'))
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

fn entry(tag: &str, url: &str) -> String {
    format!("  <{tag}><loc>{}</loc></{tag}>\n", escape(url))
}

/// What marks a file as ours. See [`is_ours`].
fn mark() -> String {
    format!("<!-- Made by {BRAND}: {REPOSITORY} -->")
}

fn document(root: &str, entries: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{}\n\
         <{root} xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{entries}</{root}>\n",
        mark()
    )
}

/// The documents that `urls` need, each within the limits.
fn split(urls: &[&str], urls_max: usize, bytes_max: usize) -> Vec<String> {
    let around = document(URL_SET, "").len();
    let mut files = Vec::new();
    let (mut entries, mut count) = (String::new(), 0);
    for url in urls {
        let next = entry("url", url);
        if count == urls_max || (count > 0 && around + entries.len() + next.len() > bytes_max) {
            files.push(document(URL_SET, &entries));
            entries.clear();
            count = 0;
        }
        entries.push_str(&next);
        count += 1;
    }
    files.push(document(URL_SET, &entries));
    files
}

/// `sitemap-2.xml` for the second part of `sitemap.xml`.
fn part_name(path: &Path, n: usize) -> String {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    match path.extension() {
        Some(extension) => format!("{stem}-{n}.{}", extension.to_string_lossy()),
        None => format!("{stem}-{n}"),
    }
}

/// Whether there is nothing at `path`, or a sitemap of an earlier crawl.
fn is_ours(path: &Path) -> Result<bool> {
    match fs::read(path) {
        Ok(bytes) => {
            let start = String::from_utf8_lossy(&bytes[..bytes.len().min(500)]).into_owned();
            Ok(start.contains(&mark()))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error).with_context(|| format!("could not read {}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::testing;
    use crate::model::HtmlData;

    fn crawl(pages: Vec<Page>) -> CrawlResult {
        testing::crawl(pages, Vec::new())
    }

    fn page(url: &str) -> Page {
        Page {
            url: url.into(),
            internal: true,
            status: Some(200),
            html: Some(HtmlData::default()),
            ..Page::default()
        }
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("crawlroad-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn only_pages_that_can_be_indexed_and_escaped() {
        let with = |url: &str, change: fn(&mut Page)| {
            let mut page = page(url);
            change(&mut page);
            page
        };
        let site = crawl(vec![
            page("https://a.com/z?a=1&b='2'"),
            page("https://a.com/"),
            with("https://a.com/gone", |p| p.status = Some(404)),
            with("https://a.com/down", |p| p.status = Some(503)),
            with("https://a.com/cut", |p| {
                p.content_type = Some("text/html".into());
                p.error = Some("bad gzip".into());
            }),
            with("https://a.com/old", |p| {
                p.status = Some(301);
                p.redirect_to = Some("https://a.com/".into());
            }),
            with("https://a.com/noindex", |p| {
                p.html.as_mut().unwrap().meta_robots = Some("noindex".into());
            }),
            with("https://a.com/copy", |p| {
                p.html.as_mut().unwrap().canonical = Some("https://a.com/".into());
            }),
            with("https://a.com/photo.jpg", |p| p.html = None),
            with("https://b.com/", |p| p.internal = false),
            page("https://blog.a.com/"),
            page("http://a.com/"),
            page(&format!("https://a.com/{}", "x".repeat(URL_CHARS_MAX))),
        ]);
        let dir = folder("one");
        let path = dir.join("sitemap.xml");
        let saved = save(&path, &site).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{}\n\
                 <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n  \
                 <url><loc>https://a.com/</loc></url>\n  \
                 <url><loc>https://a.com/z?a=1&amp;b=&apos;2&apos;</loc></url>\n</urlset>\n",
                mark()
            )
        );
        assert_eq!((saved.urls, saved.parts.len()), (2, 0));
        assert_eq!((saved.elsewhere, saved.too_long, saved.failed), (2, 1, 2));
        fs::remove_dir_all(dir).unwrap();
    }

    /// The protocol wants every URL on the host of the sitemap.
    #[test]
    fn it_is_for_the_place_where_the_start_leads() {
        let mut start = page("https://a.com/");
        start.status = Some(301);
        start.redirect_to = Some("https://www.a.com/".into());
        let site = crawl(vec![start, page("https://www.a.com/")]);
        assert_eq!(origin(&site), "https://www.a.com");
    }

    #[test]
    fn several_files_when_one_is_not_enough() {
        let urls: Vec<String> = (0..5).map(|n| format!("https://a.com/{n}")).collect();
        let site = crawl(urls.iter().map(|url| page(url)).collect());
        let dir = folder("several");
        let path = dir.join("sitemap.xml");
        let read = |name: &str| fs::read_to_string(dir.join(name)).unwrap();

        // A file of someone else stops it before anything is written.
        fs::write(dir.join("sitemap-3.xml"), "mine").unwrap();
        let error = save_within(&path, &site, 2, BYTES_MAX).unwrap_err();
        assert!(error.to_string().contains("sitemap-3.xml"), "{error}");
        assert_eq!(read("sitemap-3.xml"), "mine");
        assert!(!path.exists() && !dir.join("sitemap-1.xml").exists());
        fs::remove_file(dir.join("sitemap-3.xml")).unwrap();

        // The second time, over its own.
        for _ in 0..2 {
            let saved = save_within(&path, &site, 2, BYTES_MAX).unwrap();
            assert_eq!((saved.urls, saved.parts.len()), (5, 3));
        }
        let index = read("sitemap.xml");
        assert!(index.contains("<sitemapindex xmlns="));
        for n in 1..=3 {
            let place = format!("<sitemap><loc>https://a.com/sitemap-{n}.xml</loc></sitemap>");
            assert!(index.contains(&place), "{index}");
        }
        assert_eq!(read("sitemap-1.xml").matches("<url>").count(), 2);
        assert_eq!(read("sitemap-3.xml").matches("<url>").count(), 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn no_file_is_larger_than_the_limit() {
        let urls: Vec<String> = (0..50).map(|n| format!("https://a.com/{n}")).collect();
        let urls: Vec<&str> = urls.iter().map(String::as_str).collect();
        let files = split(&urls, URLS_MAX, 700);
        assert!(files.len() > 1 && files.iter().all(|file| file.len() <= 700));
        let count: usize = files.iter().map(|f| f.matches("<url>").count()).sum();
        assert_eq!(count, 50);
    }

    #[test]
    fn half_a_site_has_no_sitemap() {
        let path = folder("half").join("sitemap.xml");
        let error = |change: fn(&mut CrawlResult)| {
            let mut site = crawl(vec![page("https://a.com/")]);
            change(&mut site);
            save(&path, &site).unwrap_err().to_string()
        };
        assert!(error(|site| site.truncated = true).contains("--max-pages"));
        assert!(error(|site| site.interrupted = true).contains("interrupted"));
        assert!(error(|site| site.pages.clear()).contains("no page on https://a.com"));
        assert!(!path.exists());
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// The application asks for it as a text, and from crawls of every kind.
    #[test]
    fn only_a_whole_site_gives_one_to_the_application() {
        let mut site = crawl(vec![page("https://a.com/")]);
        assert!(
            one_file(&site)
                .unwrap()
                .contains("<loc>https://a.com/</loc>")
        );
        site.settings.max_depth = Some(2);
        assert!(one_file(&site).is_err());
        site.settings.max_depth = None;
        for mode in [Mode::List, Mode::Sitemap] {
            site.settings.mode = mode;
            assert!(one_file(&site).is_err());
        }
        let urls = (0..=URLS_MAX).map(|n| page(&format!("https://a.com/{n}")));
        let error = one_file(&crawl(urls.collect())).unwrap_err().to_string();
        assert!(error.contains("several files"), "{error}");
    }

    #[test]
    fn a_path_that_cannot_be_written_is_told_before() {
        let dir = folder("path");
        assert!(check_path(&dir.join("sitemap.xml")).is_ok());
        assert!(check_path(Path::new("sitemap.xml")).is_ok());
        let error = check_path(&dir).unwrap_err().to_string();
        assert!(error.contains("is a folder"), "{error}");
        let error = check_path(&dir.join("no/sitemap.xml"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("does not exist"), "{error}");
        fs::remove_dir_all(dir).unwrap();
    }
}
