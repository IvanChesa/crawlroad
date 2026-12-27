//! What is crawled and how it is asked for, run as a user would: a list of URLs,
//! only the sitemaps, own headers, fields to extract, exclusions, and the
//! sitemap that a crawl can write.

mod common;

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use common::{Reply, Site, html, serve};
use serde_json::{Value, json};

const SECRET: &str = "s3cr3t-value";

/// A folder of its own for each test, to run the program in.
fn folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("modes-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Run the program in `dir`, with `input` in its standard input. The site is
/// served by this same process, so it must not wait here.
async fn run_with(dir: &Path, args: &[&str], input: &str) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_crawlroad"));
    command.args(args).current_dir(dir);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let input = input.to_string();
    tokio::task::spawn_blocking(move || {
        let mut child = command.spawn().expect("the program runs");
        let mut stdin = child.stdin.take().unwrap();
        // It may end without reading it.
        let _ = stdin.write_all(input.as_bytes());
        drop(stdin);
        child.wait_with_output().unwrap()
    })
    .await
    .unwrap()
}

async fn run(dir: &Path, args: &[&str]) -> Output {
    run_with(dir, args, "").await
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Crawl into the folder `out` and give back what was printed, `crawl.json` and
/// the data of the report.
async fn crawl(dir: &Path, args: &[&str]) -> (String, Value, Value) {
    let output = run(dir, &[args, &["--output", "out"]].concat()).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let read = |name: &str| fs::read_to_string(dir.join("out").join(name)).unwrap();
    let report = read("report.html");
    let data = report
        .split_once(r#"id="report-data">"#)
        .and_then(|(_, rest)| rest.split_once("</script"))
        .expect("the data block")
        .0;
    (
        stdout(&output),
        serde_json::from_str(&read("crawl.json")).unwrap(),
        serde_json::from_str(data).unwrap(),
    )
}

/// The addresses in the crawl, without the site, in order.
fn paths(json: &Value, site: &Site) -> Vec<String> {
    let pages = json["crawl"]["pages"].as_array().unwrap();
    let urls = pages.iter().map(|page| page["url"].as_str().unwrap());
    let mut paths: Vec<String> = urls.map(|url| url.replace(&site.url(""), "")).collect();
    paths.sort();
    paths
}

/// The issues with this code: where, and the detail.
fn issues<'a>(json: &'a Value, code: &str) -> Vec<(&'a str, &'a str)> {
    let issues = json["issues"].as_array().unwrap().iter();
    issues
        .filter(|issue| issue["code"] == code)
        .map(|issue| {
            (
                issue["url"].as_str().unwrap(),
                issue["detail"].as_str().unwrap(),
            )
        })
        .collect()
}

fn page<'a>(json: &'a Value, url: &str) -> &'a Value {
    let mut pages = json["crawl"]["pages"].as_array().unwrap().iter();
    pages
        .find(|page| page["url"] == url)
        .unwrap_or_else(|| panic!("{url} is not in the crawl"))
}

fn sitemap(addr: std::net::SocketAddr, paths: &[&str]) -> Reply {
    let urls = paths
        .iter()
        .map(|path| format!("<url><loc>http://{addr}{path}</loc></url>"));
    Reply::Body(
        "application/xml",
        format!("<urlset>{}</urlset>", urls.collect::<String>()),
    )
}

/// `/` links to `/a`, `/cart` and a broken image; `/a`, to `/deep`. `/cart` is
/// the only one that links to `/cart/help`, and nothing links to `/orphan`.
async fn shop() -> Site {
    serve(|addr| {
        HashMap::from([
            (
                "/",
                html(
                    "The home page of the shop",
                    r#"<link rel="stylesheet" href="/gone.css">"#,
                    r#"<a href="/a">A</a> <a href="/cart">Cart</a> <img src="/no.png" alt="x">"#,
                ),
            ),
            (
                "/a",
                html("The first page", "", r#"<a href="/deep">Deep</a>"#),
            ),
            (
                "/deep",
                html("The deep page", "", "<p class=price>12 €</p>"),
            ),
            ("/old", Reply::Redirect(301, "/older")),
            ("/older", Reply::Redirect(302, "/deep")),
            (
                "/cart",
                html("The cart", "", r#"<a href="/cart/help">Help</a>"#),
            ),
            ("/cart/help", html("Help with the cart", "", "")),
            ("/orphan", html("Nobody links here", "", "")),
            (
                "/sitemap.xml",
                sitemap(addr, &["/", "/a", "/old", "/orphan", "/cart/help", "/lost"]),
            ),
        ])
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_list_asks_only_for_what_it_says() {
    let site = shop().await;
    let dir = folder("list");
    let list = format!("# checked\n{}\n/old\n\n/lost\n/a\n", site.url("/"));
    fs::write(dir.join("urls.txt"), &list).unwrap();
    // What the settings file leaves out does not count here.
    fs::write(dir.join("crawlroad.toml"), "exclude = ['/a$']").unwrap();
    let url = site.url("/");
    let (said, json, data) = crawl(&dir, &[&url, "--list", "urls.txt"]).await;

    assert_eq!(
        paths(&json, &site),
        ["/", "/a", "/deep", "/lost", "/old", "/older"]
    );
    for path in ["/cart", "/no.png", "/gone.css", "/orphan"] {
        assert_eq!(site.hits(path), 0, "{path}");
    }
    let settings = &json["crawl"]["settings"];
    assert_eq!(settings["mode"], "list");
    assert_eq!(settings["list_urls"], 4);
    assert_eq!(settings["exclude"], json!([]));
    let command = json["crawl"]["command"].as_str().unwrap();
    assert!(command.contains("--list urls.txt"), "{command}");
    assert!(!command.contains("--no-resources"), "{command}");
    assert!(said.contains("a list of 4 URLs"), "{said}");
    assert!(said.contains("Links were not followed"), "{said}");

    // Neither clicks nor a score.
    for page in json["crawl"]["pages"].as_array().unwrap() {
        assert!(page["depth"].is_null() && page["link_score"].is_null());
    }
    let links = fs::read_to_string(dir.join("out/links.csv")).unwrap();
    assert!(
        links.lines().skip(1).all(|line| line.ends_with(',')),
        "{links}"
    );
    // The problems of the URLs themselves are there.
    assert_eq!(issues(&json, "broken-page")[0].0, site.url("/lost"));
    assert_eq!(issues(&json, "redirect-chain").len(), 1);

    // The checks that did not run are not among the ones that found nothing.
    let ran: Vec<&str> = data["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule[0].as_str().unwrap())
        .collect();
    assert!(ran.contains(&"broken-page"));
    for code in ["orphan-page", "deep-page", "not-in-sitemap", "heavy-image"] {
        assert!(!ran.contains(&code), "{code}");
        assert!(issues(&json, code).is_empty(), "{code}");
    }
    assert_eq!(data["list_file"], "urls.txt");
}

/// A `meta refresh` that does not wait is a redirect; one that waits is a link.
#[tokio::test(flavor = "multi_thread")]
async fn a_list_follows_a_refresh_only_if_it_does_not_wait() {
    let refresh = |to: &str| format!(r#"<meta http-equiv="refresh" content="{to}">"#);
    let site = serve(|_| {
        HashMap::from([
            ("/now", html("It sends on", &refresh("0; url=/new"), "")),
            (
                "/wait",
                html("It waits first", &refresh("9; url=/later"), ""),
            ),
            (
                "/new",
                html("The new page", "", r#"<a href="/a?utm_source=x">A</a>"#),
            ),
            ("/later", html("The later page", "", "")),
            ("/a", html("The first page", "", "")),
        ])
    })
    .await;
    let dir = folder("refresh");
    fs::write(dir.join("urls.txt"), "/now\n/wait\n").unwrap();
    let url = site.url("/");
    let (_, json, _) = crawl(&dir, &[&url, "--list", "urls.txt"]).await;
    assert_eq!(paths(&json, &site), ["/new", "/now", "/wait"]);
    assert_eq!(site.hits("/later") + site.hits("/a"), 0);
    assert_eq!(issues(&json, "meta-refresh").len(), 2);
    // It is about a link of a page that was read, not about its target.
    let tracked = issues(&json, "tracked-internal-link");
    assert_eq!(tracked[0].0, site.url("/a?utm_source=x"));
}

/// The start page tells the menus of a site from the text of each page. Without
/// it, what the pages of a template repeat looks like a menu, and each of them
/// like a page with almost no text.
#[tokio::test(flavor = "multi_thread")]
async fn a_list_does_not_judge_how_much_text_there_is() {
    const TOWNS: [&str; 4] = ["/vic", "/reus", "/olot", "/lleida"];
    let words: Vec<String> = (0..200).map(|n| format!("word{n}")).collect();
    let template = words.join(" ");
    let site = serve(|_| {
        let page = |town| {
            let body = format!("<p>{template}</p><p>A plumber in {town}</p>");
            (town, html(&format!("Plumber in {town}"), "", &body))
        };
        HashMap::from(TOWNS.map(page))
    })
    .await;
    let dir = folder("list-text");
    fs::write(dir.join("urls.txt"), TOWNS.join("\n")).unwrap();
    let (text, json, _) = crawl(&dir, &[&site.url("/"), "--list", "urls.txt"]).await;
    for code in ["thin-content", "near-duplicate-content", "no-404-status"] {
        assert!(issues(&json, code).is_empty(), "{code}: {text}");
    }
    // Nor does it ask for an address that nobody named.
    assert!(json["crawl"]["missing_page"].is_null());
    assert_eq!(
        json["crawl"]["pages"].as_array().unwrap().len(),
        TOWNS.len()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_list_can_come_from_the_standard_input() {
    let site = shop().await;
    let dir = folder("stdin");
    let url = site.url("/");
    let args = [&url, "--list", "-", "--output", "out"];
    let output = run_with(&dir, &args, "/a\r\n/deep\r\n").await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let json = fs::read_to_string(dir.join("out/crawl.json")).unwrap();
    let json: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(paths(&json, &site), ["/a", "/deep"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn mistakes_are_told_before_asking_for_anything() {
    let site = shop().await;
    let dir = folder("mistakes");
    let url = site.url("/");
    fs::write(dir.join("other.txt"), "/a\nhttps://example.org/b\n").unwrap();
    fs::write(
        dir.join("bad.toml"),
        "[extract]\nprice = { css = '.price[' }\n",
    )
    .unwrap();
    for (args, said) in [
        (&["--list", "none.txt"][..], "could not read none.txt"),
        (
            &["--list", "other.txt"],
            "other.txt: line 2: https://example.org/b is not on",
        ),
        (&["--config", "bad.toml"], "'.price[', in the field 'price'"),
        (&["--header", "@none.txt"], "could not read none.txt"),
        (&["--header", SECRET], "'Name: value'"),
        (
            &["--save-sitemap", "no/sitemap.xml"],
            "folder no does not exist",
        ),
        (&["--save-sitemap", "."], "is a folder"),
    ] {
        let output = run(&dir, &[&[url.as_str()], args].concat()).await;
        let error = stderr(&output);
        assert_eq!(output.status.code(), Some(2), "{error}");
        assert!(error.contains(said), "'{said}' not in: {error}");
        assert!(!error.contains(SECRET), "{error}");
    }
    let both = url.replace("http://", "http://ana:pass@");
    let output = run(&dir, &[&both, "--header", "Authorization: Bearer x"]).await;
    assert!(stderr(&output).contains("only one"), "{}", stderr(&output));
    assert_eq!(site.requests().len(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn only_what_the_sitemaps_name() {
    let site = shop().await;
    let dir = folder("sitemap");
    let url = site.url("/");
    let (said, json, _) = crawl(&dir, &[&url, "--sitemap-only", "--exclude", "/cart"]).await;
    assert_eq!(
        paths(&json, &site),
        ["/", "/a", "/deep", "/lost", "/old", "/older", "/orphan"]
    );
    assert_eq!(site.hits("/cart"), 0);
    assert_eq!(json["crawl"]["settings"]["mode"], "sitemap");
    assert!(said.contains("only the sitemaps, with 6 URLs"), "{said}");
    // Of the sitemap itself there is a lot to say; of orphans, nothing.
    assert!(!issues(&json, "sitemap-not-200").is_empty() || !json["issues"][0].is_null());
    assert!(issues(&json, "orphan-page").is_empty());

    // Nothing to crawl is an error, not a clean report.
    let output = run(&dir, &[&url, "--sitemap-only", "--include", "/nothing"]).await;
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("leave out"), "{}", stderr(&output));
    let empty = serve(|_| HashMap::from([("/", html("Without a sitemap", "", ""))])).await;
    let output = run(&dir, &[&empty.url("/"), "--sitemap-only"]).await;
    assert_eq!(output.status.code(), Some(2));
    let error = stderr(&output);
    assert!(
        error.contains("no sitemap to read") && error.contains("/sitemap.xml (404)"),
        "{error}"
    );
}

/// Pages, robots.txt, sitemaps, images and what redirects: nothing takes the
/// headers to another place, and nothing writes their values.
#[tokio::test(flavor = "multi_thread")]
async fn own_headers_reach_only_the_site() {
    let other = serve(|addr| {
        HashMap::from([
            ("/landing", html("Another site", "", "")),
            (
                "/robots.txt",
                Reply::Body("text/plain", "User-agent: *".into()),
            ),
            ("/map.xml", sitemap(addr, &["/x"])),
            ("/pixel.png", Reply::Body("image/png", "x".into())),
        ])
    })
    .await;
    let to = |path: &str| -> &'static str { Box::leak(other.url(path).into_boxed_str()) };
    let (landing, robots, map) = (to("/landing"), to("/robots.txt"), to("/map.xml"));
    let pixel = other.url("/pixel.png");
    let site = serve(move |_| {
        HashMap::from([
            ("/robots.txt", Reply::Redirect(302, robots)),
            ("/sitemap.xml", Reply::Redirect(302, map)),
            (
                "/",
                html(
                    "The private site",
                    "",
                    &format!(
                        r#"<a href="/out">Out</a> <a href="{landing}">Link</a> <a href="/in">In</a>
                        <img src="{pixel}" alt="x">"#
                    ),
                ),
            ),
            ("/out", Reply::Redirect(302, landing)),
            ("/in", html("Another private page", "", "")),
        ])
    })
    .await;

    let dir = folder("headers");
    let headers = format!("\u{feff}# of the test site\nCookie: session={SECRET}\n");
    fs::write(dir.join("mine.txt"), headers).unwrap();
    let url = site.url("/");
    let token = format!("X-Preview: {SECRET}");
    let args = [
        &url,
        "--check-external",
        "--header",
        "@mine.txt",
        "--header",
        &token,
    ];
    let (said, json, data) = crawl(&dir, &args).await;

    // Every request to the site has them.
    let requests = site.requests();
    assert!(requests.len() >= 4, "{requests:?}");
    for request in &requests {
        let request = request.to_lowercase();
        assert!(
            request.contains(&format!("cookie: session={SECRET}")),
            "{request}"
        );
        assert!(
            request.contains(&format!("x-preview: {SECRET}")),
            "{request}"
        );
        assert!(request.contains("user-agent: crawlroad/"), "{request}");
    }
    // The other one was asked in every way, and got none.
    for path in ["/landing", "/robots.txt", "/map.xml", "/pixel.png"] {
        assert!(other.hits(path) > 0, "{path} was not asked for");
    }
    for request in other.requests() {
        let request = request.to_lowercase();
        assert!(!request.contains(SECRET), "{request}");
        assert!(!request.contains("cookie") && !request.contains("x-preview"));
    }

    assert!(!said.contains(SECRET), "{said}");
    assert!(
        said.contains("Cookie, X-Preview (only to http://127.0.0.1:"),
        "{said}"
    );
    for file in fs::read_dir(dir.join("out")).unwrap() {
        let path = file.unwrap().path();
        let bytes = fs::read(&path).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(!text.contains(SECRET), "{}", path.display());
    }
    assert_eq!(
        json["crawl"]["settings"]["headers"],
        json!(["Cookie", "X-Preview"])
    );
    let command = json["crawl"]["command"].as_str().unwrap();
    assert!(command.contains("--header '@headers.txt'"), "{command}");
    assert_eq!(data["headers_file"], "headers.txt");
}

#[tokio::test(flavor = "multi_thread")]
async fn fields_are_taken_from_every_page() {
    let site = shop().await;
    let dir = folder("extract");
    fs::write(
        dir.join("crawlroad.toml"),
        "[extract]\nprice = { css = '.price' }\nabout = { css = 'meta[name=description]', attribute = 'content' }\nheading = { regex = '<h1>(.*?)</h1>' }\n",
    )
    .unwrap();
    let (said, json, data) = crawl(&dir, &[&site.url("/")]).await;
    let deep = page(&json, &site.url("/deep"));
    assert_eq!(deep["extracted"]["price"], json!(["12 €"]));
    assert_eq!(deep["extracted"]["heading"], json!(["The deep page"]));
    assert_eq!(
        page(&json, &site.url("/a"))["extracted"]["price"],
        json!([])
    );
    assert!(page(&json, &site.url("/no.png")).get("extracted").is_none());

    let csv = fs::read_to_string(dir.join("out/extracted.csv")).unwrap();
    let mut lines = csv.lines();
    assert_eq!(lines.next(), Some("url,price,about,heading"));
    let row = format!("{},12 €,", site.url("/deep"));
    assert!(lines.any(|line| line.starts_with(&row)), "{csv}");
    assert!(said.contains("price on 1 page, about on 6 pages"), "{said}");
    assert!(said.contains("3 fields to extract"), "{said}");
    assert!(said.contains("extracted.csv"), "{said}");
    assert_eq!(data["settings"]["extract"][0]["css"], ".price");
    let config = json["crawl"]["config"].as_str().unwrap();
    assert!(config.contains("[extract]"), "{config}");
}

/// Leaving out a part of the site does not turn off the search for orphans in
/// the rest.
#[tokio::test(flavor = "multi_thread")]
async fn orphans_are_looked_for_when_something_is_excluded() {
    let site = shop().await;
    let dir = folder("orphans");
    let url = site.url("/");
    let (_, json, _) = crawl(&dir, &[&url, "--exclude", "/cart$"]).await;
    assert_eq!(site.hits("/cart"), 0);
    let found = issues(&json, "orphan-page");
    let detail = format!(
        "1 excluded URL was not read and may link to it: {}",
        site.url("/cart")
    );
    // The first one has its only link in the page that was not read: that is
    // why the detail is there.
    assert_eq!(
        found,
        [
            (site.url("/cart/help").as_str(), detail.as_str()),
            (site.url("/orphan").as_str(), detail.as_str()),
        ]
    );

    // What is excluded is not asked for because the sitemap names it.
    let before = site.hits("/cart/help");
    let (_, json, _) = crawl(&dir, &[&url, "--exclude", "/cart"]).await;
    assert_eq!(site.hits("/cart/help"), before);
    assert_eq!(issues(&json, "orphan-page")[0].0, site.url("/orphan"));

    // Without exclusions there is nothing to doubt.
    let (_, json, _) = crawl(&dir, &[&url]).await;
    assert_eq!(
        issues(&json, "orphan-page"),
        [(site.url("/orphan").as_str(), "")]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_sitemap_from_the_crawl() {
    let site = shop().await;
    let dir = folder("save");
    let url = site.url("/");
    let output = run(&dir, &[&url, "--save-sitemap", "sitemap.xml"]).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stdout(&output).contains("Sitemap in sitemap.xml: 6 URLs."));
    let text = fs::read_to_string(dir.join("sitemap.xml")).unwrap();
    let urls: Vec<&str> = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("<url><loc>"))
        .map(|line| line.trim_end_matches("</loc></url>"))
        .collect();
    let expected = ["/", "/a", "/cart", "/cart/help", "/deep", "/orphan"];
    assert_eq!(urls, expected.map(|path| site.url(path)));
    for invented in ["lastmod", "priority", "changefreq"] {
        assert!(!text.contains(invented));
    }

    // Cut by the limit, there is a summary but no sitemap.
    let args = [&url, "--max-pages", "2", "--save-sitemap", "half.xml"];
    let output = run(&dir, &args).await;
    assert_eq!(output.status.code(), Some(2));
    assert!(stdout(&output).contains("URLs crawled"));
    assert!(
        stderr(&output).contains("Raise --max-pages"),
        "{}",
        stderr(&output)
    );
    assert!(!dir.join("half.xml").exists());
}
