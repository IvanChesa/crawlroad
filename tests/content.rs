//! What the pages say, and the answers that cannot be read: end to end.

mod common;

use std::collections::HashMap;
use std::future::pending;

use common::{Reply, Site, html, serve};
use crawlroad::checks::{self, Issue};
use crawlroad::config::Config;
use crawlroad::crawler::crawl;
use crawlroad::model::{CrawlResult, Page};
use crawlroad::report::Summary;
use url::Url;

const MISSING: &str = "/crawlroad-asks-for-a-page-that-does-not-exist";

async fn run(site: &Site, configure: impl FnOnce(&mut Config)) -> (CrawlResult, Vec<Issue>) {
    let mut cfg = Config::new(Url::parse(&site.url("/")).unwrap());
    configure(&mut cfg);
    let result = crawl(cfg, pending(), |_| {}).await.unwrap();
    let issues = checks::analyze(&result);
    (result, issues)
}

fn page<'a>(result: &'a CrawlResult, url: &str) -> &'a Page {
    let mut pages = result.pages.iter();
    pages
        .find(|p| p.url == url)
        .unwrap_or_else(|| panic!("{url} was not crawled"))
}

fn codes<'a>(issues: &'a [Issue], url: &str) -> Vec<&'a str> {
    let of_url = issues.iter().filter(|issue| issue.url == url);
    of_url.map(|issue| &*issue.code).collect()
}

/// `n` words that no other text has.
fn words(about: &str, n: usize) -> String {
    (0..n).map(|i| format!("{about}{i} ")).collect()
}

#[tokio::test]
async fn an_answer_that_cannot_be_read_is_told_as_that() {
    let site = serve(|_| {
        let compressed = |encoding: &str, body: &[u8]| {
            let head = format!("200 OK\r\nContent-Type: text/html\r\nContent-Encoding: {encoding}");
            Reply::Bytes(head, body.to_vec())
        };
        HashMap::from([
            (
                "/",
                html(
                    "The start page of a site",
                    "",
                    r#"<a href="/gzip">Gzip</a> <a href="/zstd">Zstd</a> <a href="/cut">Cut</a>"#,
                ),
            ),
            ("/gzip", compressed("gzip", b"<title>Not gzip</title>")),
            ("/zstd", compressed("zstd", &[0x28, 0xb5, 0x2f, 0xfd, 0, 0])),
            // It promises more than it sends.
            (
                "/cut",
                Reply::Cut(
                    "200 OK\r\nContent-Type: text/html".into(),
                    r#"<html lang="en"><body><a href="/after">Go on</a><p>And th"#.into(),
                ),
            ),
            ("/after", html("A page that only one links to", "", "")),
        ])
    })
    .await;
    let (result, issues) = run(&site, |_| {}).await;
    for path in ["/gzip", "/zstd", "/cut"] {
        let url = site.url(path);
        assert_eq!(codes(&issues, &url), ["unreadable-answer"], "{path}");
        assert_eq!(
            page(&result, &url).indexability(),
            (false, "unreadable answer")
        );
    }
    for path in ["/gzip", "/zstd"] {
        assert!(page(&result, &site.url(path)).html.is_none(), "{path}");
    }
    // They are pages, not images or other files.
    let summary = Summary::new(&result, &issues);
    assert_eq!((summary.html_pages, summary.indexable_pages), (5, 2));
    // The links that could be read are followed.
    assert_eq!(page(&result, &site.url("/after")).depth, Some(2));
}

/// The routes of a site with `extra` ones.
fn shop(extra: impl IntoIterator<Item = (&'static str, Reply)>) -> HashMap<&'static str, Reply> {
    let gone = "<p>The page you are looking for does not exist.</p>";
    let article = format!("<p>{}</p>", words("errors", 200));
    let mut routes = HashMap::from([
        (
            "/",
            html(
                "The start page of the shop",
                "",
                &format!(
                    r#"<a href="/gone">Old offer</a> <a href="/article">Article</a> <p>{}</p>"#,
                    words("home", 60)
                ),
            ),
        ),
        ("/gone", html("Oops", "", gone)),
        (
            "/article",
            html("Page not found: how to fix 404 errors", "", &article),
        ),
    ]);
    routes.extend(extra);
    routes
}

#[tokio::test]
async fn one_address_that_does_not_exist_is_asked_for() {
    let site = serve(|_| shop([])).await;
    let (result, issues) = run(&site, |_| {}).await;
    assert_eq!(site.hits(MISSING), 1);
    assert_eq!(result.missing_page.as_ref().unwrap().status, Some(404));
    // It is not one of the pages of the site.
    assert!(result.pages.iter().all(|page| !page.url.ends_with(MISSING)));
    assert!(codes(&issues, &site.url("/gone")).contains(&"soft-404"));
    assert!(!codes(&issues, &site.url("/article")).contains(&"soft-404"));
    assert!(!issues.iter().any(|issue| issue.code == "no-404-status"));

    // Not when nobody is going to look at it, nor with a filter that leaves it
    // out.
    run(&site, |cfg| {
        cfg.disabled_rules = vec!["soft-404", "no-404-status"];
    })
    .await;
    run(&site, |cfg| {
        cfg.include = vec![regex::Regex::new("/(gone|article)$").unwrap()];
    })
    .await;
    assert_eq!(site.hits(MISSING), 1);
}

#[tokio::test]
async fn robots_txt_is_obeyed_there_too() {
    let robots = "User-agent: *\nDisallow: /crawlroad\n";
    let site = serve(|_| shop([("/robots.txt", Reply::Body("text/plain", robots.into()))])).await;
    let (result, _) = run(&site, |_| {}).await;
    assert_eq!(site.hits(MISSING), 0);
    assert!(result.missing_page.is_none());
}

#[tokio::test]
async fn a_site_that_never_says_404() {
    let any = || html("Laden", "", "<p>Hier ist leider nichts zu sehen</p>");
    let site = serve(|_| shop([(MISSING, any()), ("/gone", any())])).await;
    let (_, issues) = run(&site, |_| {}).await;
    assert_eq!(codes(&issues, &site.url(MISSING)), ["no-404-status"]);
    let gone = issues
        .iter()
        .find(|issue| issue.code == "soft-404")
        .unwrap();
    assert_eq!(gone.url, site.url("/gone"));
    assert_eq!(
        gone.detail,
        format!(
            "the same page as at an address that does not exist, {}; linked from 1 page, e.g. {}",
            site.url(MISSING),
            site.url("/")
        )
    );
}

/// The menu and the footer do not make short pages alike, and what a template
/// repeats does.
#[tokio::test]
async fn pages_are_compared_by_their_own_text() {
    let frame = |own: &str| {
        let menu = words("menu", 200);
        format!("<nav>{menu}</nav><main>{own}</main><footer>{menu}</footer>")
    };
    let city = |name: &str| {
        let text = words("plumber", 100);
        html(
            name,
            "",
            &frame(&format!("<p>Plumbers in {name}: {text}</p>")),
        )
    };
    let site = serve(|_| {
        let links = r#"<a href="/vic">Vic</a> <a href="/reus">Reus</a> <a href="/us">Us</a>
            <a href="/contact">Contact</a>"#;
        HashMap::from([
            (
                "/",
                html(
                    "Home",
                    "",
                    &frame(&format!("{links} {}", words("home", 60))),
                ),
            ),
            ("/vic", city("Vic")),
            ("/reus", city("Reus")),
            ("/us", html("Who we are", "", &frame(&words("us", 60)))),
            ("/contact", html("Contact", "", &frame("Write to us"))),
        ])
    })
    .await;
    let (_, issues) = run(&site, |_| {}).await;
    let found: Vec<_> = issues
        .iter()
        .filter(|issue| ["near-duplicate-content", "thin-content"].contains(&&*issue.code))
        .map(|issue| (issue.url.clone(), issue.detail.clone()))
        .collect();
    let (vic, reus) = (site.url("/vic"), site.url("/reus"));
    assert_eq!(
        found,
        [
            (reus.clone(), format!("96% the same text as {vic}")),
            (vic, format!("96% the same text as {reus}")),
            (site.url("/contact"), "4 words of its own".into()),
        ]
    );
}
