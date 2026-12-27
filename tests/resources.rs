//! What the pages load, and how the server sends it: end to end.

mod common;

use std::collections::HashMap;
use std::future::pending;
use std::io::Write;
use std::path::Path;
use std::process::Command;

use common::{Reply, Site, html, serve};
use crawlroad::checks::{self, Issue};
use crawlroad::config::Config;
use crawlroad::crawler::crawl;
use crawlroad::explanations::Lang;
use crawlroad::model::{CrawlResult, LoadKind, Loaded, Page};
use crawlroad::report::write_files;
use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::{Value, json};
use url::Url;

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

fn gzip(text: &str) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(text.as_bytes()).unwrap();
    encoder.finish().unwrap()
}

const CSS: &str = "text/css";
const JS: &str = "text/javascript";

/// Three pages with the same style sheet, which brings another one and two
/// fonts, and some files that do not get there.
async fn site_with_files() -> Site {
    serve(|_| {
        let body = |kind, text: &str| Reply::Body(kind, text.into());
        let head = r#"<link rel="stylesheet" href="/css/main.css">"#;
        let home = format!(
            r#"{head}<script src="/gone.js"></script><script src="/old.js"></script>
               <script src="/private/x.js"></script><script src="/app.js"></script>
               <script src="http://localhost:9/other.js"></script>
               <script type="application/ld+json">{{}}</script>"#
        );
        HashMap::from([
            (
                "/",
                html(
                    "Home page of a site with files",
                    &home,
                    r#"<a href="/a">A</a> <a href="/b">B</a> <img src="/photo.jpg" alt="A photo">"#,
                ),
            ),
            ("/a", html("The page A of a site with files", head, "")),
            (
                "/b",
                html(
                    "The page B of a site with files",
                    &format!(r#"{head}<script src="/gone.js"></script>"#),
                    "",
                ),
            ),
            (
                "/css/main.css",
                body(
                    CSS,
                    r#"@import "more.css";
                       @font-face { font-family: X; src: url(../fonts/x.woff2) format("woff2"),
                           url(../fonts/x.woff) format("woff") }"#,
                ),
            ),
            (
                "/css/more.css",
                body(
                    CSS,
                    "@font-face { src: url(gone.woff2) } @import 'main.css';",
                ),
            ),
            ("/fonts/x.woff2", body("font/woff2", "not really a font")),
            ("/old.js", Reply::Redirect(301, "/new.js")),
            // What a site with a single page answers to anything.
            ("/new.js", html("The home page once more", "", "")),
            ("/app.js", body(JS, "let x = 1;")),
            ("/private/x.js", body(JS, "let x = 1;")),
            (
                "/photo.jpg",
                Reply::Body("image/jpeg", "x".repeat(600 * 1024)),
            ),
            (
                "/robots.txt",
                body("text/plain", "User-agent: *\nDisallow: /private/\n"),
            ),
        ])
    })
    .await
}

#[tokio::test]
async fn the_files_of_the_pages_are_checked_once() {
    let site = site_with_files().await;
    let (result, issues) = run(&site, |_| {}).await;
    for path in [
        "/css/main.css",
        "/css/more.css",
        "/css/gone.woff2",
        "/fonts/x.woff2",
        "/gone.js",
        "/old.js",
        "/new.js",
        "/app.js",
    ] {
        assert_eq!(site.hits(path), 1, "{path}");
    }
    // Browsers only ask for the first format they know. robots.txt is obeyed.
    assert_eq!(site.hits("/fonts/x.woff"), 0);
    assert_eq!(site.hits("/private/x.js"), 0);
    assert!(page(&result, &site.url("/private/x.js")).blocked_by_robots);
    assert!(result.pages.iter().all(|page| page.internal));

    // Who loads them, whatever is in between.
    let loaded = |path: &str| page(&result, &site.url(path)).loaded.clone();
    let by = |kind, pages, stylesheet: Option<&str>| {
        Some(Loaded {
            kind,
            pages,
            example: site.url("/"),
            stylesheet: stylesheet.map(|path| site.url(path)),
        })
    };
    assert_eq!(loaded("/css/main.css"), by(LoadKind::Stylesheet, 3, None));
    assert_eq!(
        loaded("/css/more.css"),
        by(LoadKind::Stylesheet, 3, Some("/css/main.css"))
    );
    assert_eq!(
        loaded("/css/gone.woff2"),
        by(LoadKind::Font, 3, Some("/css/more.css"))
    );
    assert_eq!(loaded("/gone.js"), by(LoadKind::Script, 2, None));
    assert_eq!(loaded("/new.js"), None);
    assert_eq!(loaded("/a"), None);
    assert_eq!(page(&result, &site.url("/css/main.css")).depth, Some(1));
    // It is a page for whoever visits it, but here it is a script.
    assert!(page(&result, &site.url("/new.js")).html.is_none());

    // One finding for each file that does not get there, and no other.
    let home = site.url("/");
    let mut found: Vec<_> = issues
        .iter()
        .filter(|issue| {
            ["broken", "fetch-error", "heavy", "redirect", "blocked"]
                .iter()
                .any(|start| issue.code.starts_with(start))
        })
        .map(|issue| (&*issue.code, issue.url.clone(), issue.detail.clone()))
        .collect();
    found.sort();
    assert_eq!(
        found,
        [
            (
                "broken-resource",
                site.url("/css/gone.woff2"),
                format!(
                    "font: 404; named in {}; used by 3 pages, e.g. {home}",
                    site.url("/css/more.css")
                )
            ),
            (
                "broken-resource",
                site.url("/gone.js"),
                format!("script: 404; used by 2 pages, e.g. {home}")
            ),
            (
                "broken-resource",
                site.url("/old.js"),
                format!(
                    "script: redirects to {}, a web page comes instead of the file; \
                     used by 1 page, e.g. {home}",
                    site.url("/new.js")
                )
            ),
            (
                "heavy-image",
                site.url("/photo.jpg"),
                format!("600 KB; used by 1 page, e.g. {home}")
            ),
        ]
    );
}

#[tokio::test]
async fn the_files_of_the_pages_are_optional_and_go_last() {
    let site = site_with_files().await;
    let (result, issues) = run(&site, |cfg| cfg.check_resources = false).await;
    assert_eq!(result.pages.len(), 4);
    assert!(!result.settings.check_resources);
    assert!(!issues.iter().any(|issue| issue.code == "broken-resource"));
    assert_eq!(site.hits("/css/main.css"), 0);

    // They never take the place of a page.
    let site = site_with_files().await;
    let (result, _) = run(&site, |cfg| cfg.max_pages = 5).await;
    assert!(result.truncated);
    for path in ["/", "/a", "/b", "/photo.jpg"] {
        assert_eq!(page(&result, &site.url(path)).status, Some(200), "{path}");
    }

    // The other limits are for them too.
    let site = site_with_files().await;
    let (result, _) = run(&site, |cfg| cfg.max_depth = Some(0)).await;
    assert_eq!(result.pages.len(), 1);
    let (result, _) = run(&site, |cfg| {
        cfg.exclude = vec![regex::Regex::new(r"\.js$").unwrap()];
    })
    .await;
    assert!(result.pages.iter().all(|page| !page.url.ends_with(".js")));
    page(&result, &site.url("/fonts/x.woff2"));
}

#[tokio::test]
async fn files_of_other_sites_are_checked_on_request() {
    let other = serve(|_| {
        HashMap::from([(
            "/x.css",
            Reply::Body(CSS, "@font-face { src: url(/not-ours.woff2) }".into()),
        )])
    })
    .await;
    let elsewhere = |path: &str| format!("http://localhost:{}{path}", other.addr.port());
    let head = format!(
        r#"<link rel="stylesheet" href="{}"><script src="{}"></script>"#,
        elsewhere("/x.css"),
        elsewhere("/gone.js")
    );
    let site = serve(move |_| {
        let home = html("A page with files of another site", &head, "");
        HashMap::from([("/", home)])
    })
    .await;
    let (result, _) = run(&site, |_| {}).await;
    assert_eq!(result.pages.len(), 1);

    let (result, issues) = run(&site, |cfg| cfg.check_external = true).await;
    assert_eq!(result.pages.len(), 3);
    assert_eq!(other.hits("/not-ours.woff2"), 0);
    let found: Vec<_> = issues
        .iter()
        .filter(|issue| issue.url == elsewhere("/gone.js"))
        .map(|issue| &*issue.code)
        .collect();
    assert_eq!(found, ["broken-resource"]);
}

#[tokio::test]
async fn compressed_answers_are_read_and_remembered() {
    let site = serve(|addr| {
        let page = |title: &str, body: &str| match html(title, "", body) {
            Reply::Body(_, text) => text,
            _ => unreachable!(),
        };
        let packed = |head: &str, body: Vec<u8>| {
            Reply::Bytes(
                format!("200 OK\r\nContent-Encoding: gzip\r\n{head}"),
                body,
            )
        };
        let text = page(
            "A page that comes compressed",
            &format!(
                "<link rel=stylesheet href=/x.css>{}<a href=\"/cut\">Cut</a> <a href=\"/doc.pdf\">Doc</a>",
                "The same words. ".repeat(500)
            ),
        );
        let mut cut = gzip(&page("A page that comes damaged", &text));
        cut.truncate(cut.len() - 20);
        HashMap::from([
            (
                "/",
                packed(
                    "Content-Type: text/html\r\nCache-Control: max-age=60\r\nCache-Control: public",
                    gzip(&text),
                ),
            ),
            ("/cut", packed("Content-Type: text/html", cut)),
            (
                "/x.css",
                packed(
                    "Content-Type: text/css",
                    gzip("@font-face { src: url(gone.woff2) }"),
                ),
            ),
            (
                "/doc.pdf",
                Reply::Raw(
                    format!(
                        "200 OK\r\nContent-Type: application/pdf\r\n\
                         Link: <http://{addr}/>; rel=\"canonical\""
                    ),
                    "not really a PDF".into(),
                ),
            ),
        ])
    })
    .await;
    let (result, issues) = run(&site, |_| {}).await;

    let home = page(&result, &site.url("/"));
    let read = home.html.as_ref().unwrap();
    assert_eq!(read.title.as_deref(), Some("A page that comes compressed"));
    assert!(read.word_count > 1500);
    assert_eq!(home.content_encoding.as_deref(), Some("gzip"));
    assert!(home.size_bytes > Some(8000) && home.transferred_bytes < Some(1000));
    assert_eq!(home.cache_control.as_deref(), Some("max-age=60, public"));
    assert_eq!(home.cached_for_secs, Some(60));
    // The style sheet was read too.
    assert_eq!(page(&result, &site.url("/gone.woff2")).status, Some(404));

    // What came before the damage is kept, with the reason.
    let cut = page(&result, &site.url("/cut"));
    assert!(
        cut.error
            .as_ref()
            .unwrap()
            .starts_with("bad response body: bad gzip")
    );
    assert!(cut.html.as_ref().unwrap().title.is_some());

    // The canonical of a PDF can only be in the header.
    let pdf = page(&result, &site.url("/doc.pdf"));
    assert_eq!(pdf.canonical(), Some(site.url("/").as_str()));
    assert_eq!(pdf.indexability(), (false, "canonicalised"));
    assert!(
        issues
            .iter()
            .any(|issue| issue.code == "canonicalised" && issue.url == pdf.url)
    );
}

/// The rules about servers say nothing of the user's own computer. Here the
/// test server is the proxy of the program, so it can have any name.
#[tokio::test]
async fn how_a_server_sends_its_files() {
    let proxy = serve(|_| {
        let plain = "x ".repeat(2000);
        let head = r#"<link rel="stylesheet" href="/x.css"><script src="/x.js"></script>
                      <script src="/kept.js"></script>"#;
        let page = |title: &str, body: &str| match html(title, head, body) {
            Reply::Body(_, text) => text,
            _ => unreachable!(),
        };
        let first = page(
            "The first page of the shop",
            &format!("<a href=\"/b\">B</a> {plain}"),
        );
        let second = page("The second page of the shop", &plain);
        HashMap::from([
            (
                "/",
                Reply::Raw(
                    "200 OK\r\nContent-Type: text/html\r\nCache-Control: no-store".into(),
                    first,
                ),
            ),
            (
                "/b",
                Reply::Bytes(
                    "200 OK\r\nContent-Type: text/html\r\nContent-Encoding: gzip".into(),
                    gzip(&second),
                ),
            ),
            ("/x.css", Reply::Body(CSS, "a { color: red }".into())),
            (
                "/x.js",
                Reply::Raw(
                    "200 OK\r\nContent-Type: text/javascript\r\nCache-Control: max-age=3600".into(),
                    plain,
                ),
            ),
            (
                "/kept.js",
                Reply::Raw(
                    "200 OK\r\nContent-Type: text/javascript\r\n\
                     Cache-Control: max-age=31536000, immutable"
                        .into(),
                    "let x = 1;".into(),
                ),
            ),
        ])
    })
    .await;
    let mut command = Command::new(env!("CARGO_BIN_EXE_crawlroad"));
    command
        .args(["http://shop.test/", "--delay", "1"])
        .env("HTTP_PROXY", proxy.url(""))
        .env_remove("NO_PROXY")
        .env_remove("no_proxy");
    let output = tokio::task::spawn_blocking(move || command.output().unwrap())
        .await
        .unwrap();
    let said = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "http://shop.test/  1 of 2 pages",
        "http://shop.test/x.js  1 of 2 scripts",
        "http://shop.test/x.css  no cache time; 1 of 1 style sheet",
        "http://shop.test/x.js  kept for 1 hour; 1 of 2 scripts",
    ] {
        assert!(said.contains(expected), "{expected}\n{said}");
    }
    for code in ["no-compression", "short-cache", "no-store-page"] {
        assert!(said.contains(code), "{code}\n{said}");
    }
    assert!(!said.contains("missing-hsts"), "{said}");
}

#[tokio::test]
async fn the_report_says_who_loads_each_file() {
    let site = site_with_files().await;
    let (result, issues) = run(&site, |_| {}).await;
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("loaded");
    write_files(&dir, &result, &issues, None, Lang::Es).unwrap();
    let report = std::fs::read_to_string(dir.join("report.html")).unwrap();
    let start = report.find("id=\"report-data\">").unwrap() + "id=\"report-data\">".len();
    let data = &report[start..start + report[start..].find("</script").unwrap()];
    let data: Value = serde_json::from_str(data).unwrap();
    let pages = data["pages"].as_array().unwrap();
    let at = |path: &str| pages.iter().position(|p| p["u"] == site.url(path)).unwrap();
    assert_eq!(
        pages[at("/css/gone.woff2")]["lo"],
        json!({"kind": "font", "n": 3, "eg": at("/"), "css": at("/css/more.css")})
    );
    assert_eq!(
        pages[at("/gone.js")]["lo"],
        json!({"kind": "script", "n": 2, "eg": at("/")})
    );
    let titles = data["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| &rule[2]);
    assert!(
        titles
            .into_iter()
            .any(|title| title == "Imagen de más de 500 KB")
    );
}
