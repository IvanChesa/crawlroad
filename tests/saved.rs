//! What `--output` leaves, as something to compare with another day: the same
//! site gives the same files, and `crawl.json` can be read again.

mod common;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::future::pending;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use common::{Reply, Site, html, serve, serve_unevenly};
use crawlroad::checks::{Issue, analyze};
use crawlroad::config::Config;
use crawlroad::crawler::crawl;
use crawlroad::explanations::Lang;
use crawlroad::model::CrawlResult;
use crawlroad::report::write_files;
use crawlroad::saved;
use url::Url;

fn folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("saved-{name}"));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn files(dir: &Path) -> BTreeMap<String, String> {
    let files = fs::read_dir(dir).unwrap().map(|file| file.unwrap());
    let named = files.map(|file| {
        let name = file.file_name().into_string().unwrap();
        (name, fs::read_to_string(file.path()).unwrap())
    });
    named.collect()
}

fn text(about: &str, n: usize) -> String {
    let words = (0..n).map(|i| format!("{about}{} ", i * 7919 % 193));
    format!("<p>{}</p>", words.collect::<String>())
}

/// Forty pages that link to each other in many ways, with problems of most
/// kinds, on a server that answers in any order.
async fn planted_site() -> Site {
    serve_unevenly(15, |addr| {
        let mut routes = HashMap::new();
        let mut add = |path: String, reply| routes.insert(&*path.leak(), reply);
        let css = r#"<link rel="stylesheet" href="/a.css"><script src="/b.js"></script>"#;
        let mut menu = String::new();
        for i in 0..20 {
            menu += &format!(r#"<a href="/p/{i}">Page {i}</a> "#);
            let title = if i % 5 == 0 {
                "A title that several have".into()
            } else {
                format!("Page number {i} of the site")
            };
            let about = if i % 6 == 2 {
                "same".into()
            } else {
                format!("p{i}x")
            };
            let mut head = css.to_string();
            if i % 4 == 1 {
                head += &format!(
                    r#"<link rel="canonical" href="http://{addr}/p/{}">"#,
                    (i + 4) % 20
                );
            }
            if i % 7 == 3 {
                head += r#"<meta http-equiv="refresh" content="3; url=/p/1">"#;
            }
            head += &format!(r#"<link rel="alternate" hreflang="es" href="/es/{i}">"#);
            let body = format!(
                r#"{}<a href="/p/{}">Next</a> <a href="/deep/{i}?utm_source=x{i}">Deep</a>
                <a href="/gone/{}">Gone</a> <a href="/shop/{}/">Shop</a> <a href="/shop/{}">Shop</a>
                <a href="/r/{i}">Moved</a> <img src="/i{i}.png">"#,
                text(&about, 180),
                (i * 7 + 1) % 20,
                i % 4,
                i % 3,
                (i + 1) % 3,
            );
            add(format!("/p/{i}"), html(&title, &head, &body));
            let head = if i % 9 == 0 {
                r#"<meta name="robots" content="noindex">"#
            } else {
                ""
            };
            let body = text(&format!("d{i}x"), 180);
            add(
                format!("/deep/{i}?utm_source=x{i}"),
                html(&format!("Deep page number {i}"), head, &body),
            );
            if i % 2 == 0 {
                add(
                    format!("/es/{i}"),
                    html(&format!("Spanish page number {i}"), "", &body),
                );
            }
            add(
                format!("/r/{i}"),
                Reply::Redirect(302, ["/hop/a", "/hop/b", "/loop/in"][i % 3]),
            );
        }
        for i in 0..3 {
            for slash in ["", "/"] {
                let title = format!("Shop number {i} of the site");
                add(
                    format!("/shop/{i}{slash}"),
                    html(&title, css, &text(&format!("s{i}x"), 180)),
                );
            }
        }
        add("/hop/a".into(), Reply::Redirect(301, "/hop/b"));
        add("/hop/b".into(), Reply::Redirect(301, "/p/2"));
        add("/loop/in".into(), Reply::Redirect(301, "/loop/b"));
        add("/loop/b".into(), Reply::Redirect(301, "/loop/a"));
        add("/loop/a".into(), Reply::Redirect(301, "/loop/b"));
        add("/".into(), html("The home page of the site", css, &menu));
        let style = "@font-face { font-family: x; src: url(/gone.woff2) }".repeat(40);
        add("/a.css".into(), Reply::Body("text/css", style));
        add(
            "/b.js".into(),
            Reply::Body("text/javascript", "//".repeat(2000)),
        );
        add(
            "/robots.txt".into(),
            Reply::Body(
                "text/plain",
                format!("User-agent: *\nDisallow: /p/13\nSitemap: http://{addr}/sitemap.xml\n"),
            ),
        );
        let listed = ["/", "/p/1", "/orphan", "/gone/1", "/hop/a", "/es/4"];
        let listed = listed.map(|path| format!("<url><loc>http://{addr}{path}</loc></url>"));
        add(
            "/sitemap.xml".into(),
            Reply::Body(
                "application/xml",
                format!("<urlset>{}</urlset>", listed.concat()),
            ),
        );
        add(
            "/orphan".into(),
            html("A page that nobody links to", "", &text("o", 180)),
        );
        routes
    })
    .await
}

/// Crawl and write, without what depends on the clock.
async fn files_of(
    site: &Site,
    dir: &str,
    change: impl FnOnce(&mut Config),
) -> BTreeMap<String, String> {
    let mut cfg = Config::new(Url::parse(&site.url("/")).unwrap());
    change(&mut cfg);
    let mut crawl = crawl(cfg, pending(), |_| {}).await.unwrap();
    crawl.started = "2026-12-27T00:00:00+01:00".into();
    crawl.duration = Duration::ZERO;
    let missing = crawl.missing_page.iter_mut();
    for page in crawl.pages.iter_mut().chain(missing) {
        page.response_ms = None;
    }
    let dir = folder(dir);
    write_files(&dir, &crawl, &analyze(&crawl), None, Lang::En).unwrap();
    files(&dir)
}

/// The page has a random word that says which scripts are its own.
fn without_nonce(report: &str) -> String {
    let start = report.find("nonce-").expect("a nonce") + "nonce-".len();
    let nonce: String = report[start..].chars().take_while(|c| *c != '\'').collect();
    assert!(nonce.len() > 10, "{nonce}");
    report.replace(&nonce, "")
}

fn assert_same(one: &BTreeMap<String, String>, other: &BTreeMap<String, String>) {
    assert!(one.keys().eq(other.keys()));
    for (name, text) in one {
        let other = &other[name];
        let (text, other) = if name == "report.html" {
            (&without_nonce(text), &without_nonce(other))
        } else {
            (text, other)
        };
        let different = text.lines().zip(other.lines()).find(|(a, b)| a != b);
        assert_eq!(different, None, "{name}");
        assert_eq!(text.len(), other.len(), "{name}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_same_site_gives_the_same_files() {
    let site = planted_site().await;
    let whole = files_of(&site, "whole", |cfg| cfg.concurrency = 24).await;
    // There is a lot to get wrong.
    let issues = whole["issues.csv"].lines().skip(1);
    let codes: BTreeSet<_> = issues.map(|row| row.split(',').nth(1).unwrap()).collect();
    assert!(codes.len() >= 25, "{} {codes:?}", codes.len());
    for i in 0..3 {
        let again = files_of(&site, &format!("whole-{i}"), |cfg| cfg.concurrency = 24).await;
        assert_same(&whole, &again);
    }
    // One at a time or many, it is the same crawl.
    let slow = files_of(&site, "slow", |cfg| cfg.concurrency = 1).await;
    assert_eq!(slow["pages.csv"], whole["pages.csv"]);
    assert_eq!(slow["issues.csv"], whole["issues.csv"]);

    // Where a limit cuts does not depend on who answers first.
    for max_pages in [7, 40] {
        let cut = |cfg: &mut Config| (cfg.concurrency, cfg.max_pages) = (24, max_pages);
        let one = files_of(&site, "cut", cut).await;
        let other = files_of(&site, "cut-again", cut).await;
        assert_same(&one, &other);
    }
    let shallow = |cfg: &mut Config| (cfg.concurrency, cfg.max_depth) = (24, Some(1));
    let one = files_of(&site, "shallow", shallow).await;
    assert_same(&one, &files_of(&site, "shallow-again", shallow).await);
}

async fn run(site: &Site) -> (CrawlResult, Vec<Issue>) {
    let cfg = Config::new(Url::parse(&site.url("/")).unwrap());
    let crawl = crawl(cfg, pending(), |_| {}).await.unwrap();
    let issues = analyze(&crawl);
    (crawl, issues)
}

#[tokio::test]
async fn a_crawl_is_read_as_it_was() {
    let (crawl, issues) = run(&planted_site().await).await;
    let dir = folder("read");
    write_files(&dir, &crawl, &issues, None, Lang::Es).unwrap();
    let read = saved::read(&dir).unwrap();
    assert_eq!(*read.issues, issues);
    let pages = crawl.pages.iter().zip(&read.crawl.pages);
    for (page, read) in pages {
        assert_eq!(read.url, page.url);
        assert_eq!(read.status, page.status);
        assert_eq!(read.canonical(), page.canonical(), "{}", page.url);
        assert_eq!(read.indexability(), page.indexability(), "{}", page.url);
    }
    let mut again = Vec::new();
    read.write(&mut again).unwrap();
    assert!(again == fs::read(dir.join(saved::FILE)).unwrap());
}

/// A problem that is told once, on an example, is the same problem when the
/// example is another. The ones of a whole server are in the unit tests: nobody
/// sets up the one of their own computer for them.
#[tokio::test]
async fn a_problem_keeps_its_key_when_its_example_changes() {
    let site = |first: &'static str| {
        serve(move |_| {
            let big = text("x", 400);
            let mut routes = HashMap::new();
            let mut menu = String::new();
            for name in ["a", "b", "c"].iter().filter(|name| **name >= first) {
                menu += &format!(
                    r#"<a href="/{name}">A</a> <a href="/{name}/">B</a> <a href="/{name}?utm_source=x">C</a>"#
                );
                let refresh = r#"<meta http-equiv="refresh" content="5; url=/end">"#;
                let page = |title: &str| html(title, refresh, &big);
                for path in ["", "/", "?utm_source=x"] {
                    routes.insert(
                        &*format!("/{name}{path}").leak(),
                        page(&format!("The page called {name}")),
                    );
                }
            }
            routes.insert("/", html("The home page of the site", "", &menu));
            routes.insert("/end", html("The end of the whole site", "", &big));
            routes
        })
    };
    let told = |issues: &[Issue], port: u16| -> BTreeMap<(String, String), String> {
        let short = |text: &str| text.replace(&format!(":{port}"), "");
        let once = issues.iter().filter(|issue| issue.about.is_some());
        once.map(|i| ((i.code.to_string(), short(i.key())), short(&i.url)))
            .collect()
    };
    let (one, other) = (site("a").await, site("b").await);
    let one = told(&run(&one).await.1, one.addr.port());
    let other = told(&run(&other).await.1, other.addr.port());
    assert!(one.keys().eq(other.keys()), "{one:#?} {other:#?}");
    let expected = [
        ("meta-refresh", "http://127.0.0.1/end"),
        ("parameter-duplicate", "http://127.0.0.1"),
        ("trailing-slash-duplicate", "http://127.0.0.1"),
        ("tracked-internal-link", "http://127.0.0.1"),
    ];
    for (code, key) in expected {
        let key = (code.to_string(), key.to_string());
        assert!(one.contains_key(&key), "{key:?} is not in {one:#?}");
        assert_ne!(one[&key], other[&key], "{code}");
    }
}

/// The password of the URL is looked for in `tests/report.rs`.
#[tokio::test]
async fn the_values_of_the_headers_are_not_saved() {
    let site = serve(|_| HashMap::from([("/", html("A site behind a header", "", ""))])).await;
    let dir = folder("headers");
    let mut command = Command::new(env!("CARGO_BIN_EXE_crawlroad"));
    command
        .args([&site.url("/"), "--header", "X-Api-Key: t0psecret-value"])
        .arg("--output")
        .arg(&dir);
    let ran = tokio::task::spawn_blocking(move || command.output().unwrap())
        .await
        .unwrap();
    assert!(ran.status.success());
    assert!(
        site.requests()
            .iter()
            .any(|head| head.contains("t0psecret-value"))
    );
    let files = files(&dir);
    assert!(files.keys().all(|name| !name.ends_with(".part")));
    for (name, text) in &files {
        assert!(!text.contains("t0psecret"), "{name}");
    }
    // That it was sent changes what the site answers: it is said, by name.
    let read = saved::read(&dir).unwrap();
    assert_eq!(read.crawl.settings.headers.len(), 1);
    assert!(read.crawl.settings.headers[0].eq_ignore_ascii_case("x-api-key"));
}

/// The files of the last crawl are not lost because this one cannot be written.
#[tokio::test]
async fn a_file_that_cannot_be_written_does_not_take_the_others() {
    let (crawl, issues) = run(&planted_site().await).await;
    let dir = folder("whole-or-not");
    write_files(&dir, &crawl, &issues, None, Lang::En).unwrap();
    let before = files(&dir);
    // Something is where the last file is prepared.
    fs::create_dir(dir.join("crawl.json.part")).unwrap();
    let error = write_files(&dir, &crawl, &[], None, Lang::Es).unwrap_err();
    assert!(format!("{error:#}").contains("crawl.json"), "{error:#}");
    fs::remove_dir(dir.join("crawl.json.part")).unwrap();
    assert_eq!(files(&dir), before);
}
