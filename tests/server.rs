//! The local application, from outside: what a page asks for, and what anybody
//! else tries. Always with temporary folders.

mod common;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::{BufRead, BufReader};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::bail;
use common::{Reply, Site, html, serve, serve_unevenly};
use crawlroad::kept::Kept;
use crawlroad::server::{self, Closer, Options, Pace, Started};
use regex::Regex;
use reqwest::{Method, Response, StatusCode};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpSocket, TcpStream};
use tokio::task::JoinHandle;

/// Nobody answers here.
const NOWHERE: &str = "127.0.0.1:9";

const SECRET: &str = "s3cr3t-value";

fn folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("server-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Something in the place of the Recycle Bin: next to the folder.
fn bin(path: &Path) -> anyhow::Result<()> {
    let bin = path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .with_extension("bin");
    fs::create_dir_all(&bin)?;
    let n = fs::read_dir(&bin)?.count();
    Ok(fs::rename(path, bin.join(n.to_string()))?)
}

fn no_bin(_: &Path) -> anyhow::Result<()> {
    bail!("this disk has none")
}

/// Something in the place of the window of the system: it writes down what it
/// was asked to open.
fn opened(path: &Path) -> anyhow::Result<()> {
    let list = path.with_extension("opened");
    let before = fs::read_to_string(&list).unwrap_or_default();
    Ok(fs::write(list, format!("{before}{}\n", path.display()))?)
}

/// The usual one is for people: here everything is faster.
fn pace() -> Pace {
    Pace {
        rest: Duration::from_millis(10),
        beat: Duration::from_millis(100),
        turn: Duration::from_secs(60),
        patience: Duration::from_secs(30),
    }
}

/// A server in this same process, with a page that has come in.
struct App {
    dir: PathBuf,
    base: String,
    key: String,
    http: reqwest::Client,
    closer: Closer,
    task: JoinHandle<()>,
}

async fn app(name: &str) -> App {
    app_with(name, pace(), bin).await
}

async fn app_with(name: &str, pace: Pace, bin: fn(&Path) -> anyhow::Result<()>) -> App {
    let dir = folder(name);
    let options = Options {
        kept: Kept::with_bin(dir.join("crawls"), bin),
        port: Some(0),
        state: dir.join("state"),
        pace,
        open_folder: opened,
    };
    let Started::Here(server) = server::start(options).await.unwrap() else {
        panic!("nobody else has this folder");
    };
    let base = server.address().to_string();
    let page = server.new_page();
    let ticket = page.strip_prefix(&format!("{base}/#")).unwrap().to_string();
    let closer = server.closer();
    let task = tokio::spawn(server.run());
    let mut app = App {
        dir,
        base,
        key: String::new(),
        http: reqwest::Client::builder().no_proxy().build().unwrap(),
        closer,
        task,
    };
    let key = app.post("/api/enter", json!({"ticket": ticket})).await;
    app.key = key["key"].as_str().unwrap().to_string();
    app
}

impl App {
    fn request(&self, method: Method, path: &str) -> reqwest::RequestBuilder {
        let request = self.http.request(method, format!("{}{path}", self.base));
        request.bearer_auth(&self.key)
    }

    async fn send(&self, method: Method, path: &str, body: Value) -> (StatusCode, Value) {
        let mut request = self.request(method, path);
        if !body.is_null() {
            request = request.header("content-type", "application/json");
            request = request.body(body.to_string());
        }
        read(request.send().await.unwrap()).await
    }

    async fn get(&self, path: &str) -> Value {
        let (status, body) = self.send(Method::GET, path, Value::Null).await;
        assert_eq!(status, 200, "{path}: {body}");
        body
    }

    async fn get_text(&self, path: &str) -> String {
        let answer = self.request(Method::GET, path).send().await.unwrap();
        assert_eq!(answer.status(), 200, "{path}");
        answer.text().await.unwrap()
    }

    async fn post(&self, path: &str, body: Value) -> Value {
        let (status, answer) = self.send(Method::POST, path, body).await;
        assert_eq!(status, 200, "{path}: {answer}");
        answer
    }

    /// The status and the code of an error.
    async fn refused(&self, method: Method, path: &str, body: Value) -> (u16, String) {
        let (status, body) = self.send(method, path, body).await;
        let code = body["error"]["code"].as_str();
        let code = code.unwrap_or_else(|| panic!("{path}: {body}"));
        (status.as_u16(), code.to_string())
    }

    async fn start(&self, options: Value) -> String {
        let job = self.post("/api/job", options).await;
        job["job"].as_str().unwrap().to_string()
    }

    async fn stream(&self, job: &str, from: usize) -> Stream {
        let path = format!("/api/stream?job={job}&from={from}");
        let answer = self.request(Method::GET, &path).send().await.unwrap();
        assert_eq!(answer.status(), 200);
        Stream {
            answer,
            left: Vec::new(),
        }
    }

    /// Crawl until the end, and how it ended.
    async fn crawl(&self, options: Value) -> Value {
        let job = self.start(options).await;
        let mut stream = self.stream(&job, 0).await;
        stream.until("ended").await["outcome"].clone()
    }

    /// Crawl and keep it: its identifier.
    async fn kept(&self, options: Value) -> String {
        let outcome = self.crawl(options).await;
        assert_eq!(outcome["kind"], "kept", "{outcome}");
        outcome["crawl"].as_str().unwrap().to_string()
    }

    async fn link(&self, asked: Value) -> Value {
        self.post("/api/files", asked).await
    }

    /// As the browser does it: without the key.
    async fn open(&self, url: &str) -> Response {
        let url = format!("{}{url}", self.base);
        self.http.get(url).send().await.unwrap()
    }

    async fn close(self) {
        self.closer.close();
        self.task.await.unwrap();
    }
}

async fn read(answer: Response) -> (StatusCode, Value) {
    let status = answer.status();
    let text = answer.text().await.unwrap();
    let json = serde_json::from_str(&text);
    (status, json.unwrap_or_else(|_| panic!("{status}: {text}")))
}

struct Stream {
    answer: Response,
    left: Vec<u8>,
}

impl Stream {
    /// `None` when it ends.
    async fn next(&mut self) -> Option<Value> {
        loop {
            if let Some(end) = self.left.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = self.left.drain(..=end).collect();
                return Some(serde_json::from_slice(&line).unwrap());
            }
            let more = tokio::time::timeout(Duration::from_secs(30), self.answer.chunk());
            let more = more.await.expect("the stream says something");
            self.left.extend_from_slice(&more.ok()??);
        }
    }

    /// Skip the others until there is one of this type.
    async fn until(&mut self, kind: &str) -> Value {
        loop {
            let message = self.next().await;
            let message = message.unwrap_or_else(|| panic!("it ended without {kind}"));
            if message["type"] == kind {
                return message;
            }
        }
    }

    /// The URLs until the crawl ends.
    async fn urls(&mut self) -> Vec<String> {
        let mut urls = Vec::new();
        loop {
            let message = self.next().await.expect("it has not ended");
            match message["type"].as_str().unwrap() {
                "urls" => {
                    let rows = message["rows"].as_array().unwrap();
                    urls.extend(
                        rows.iter()
                            .map(|row| row["u"].as_str().unwrap().to_string()),
                    );
                }
                "ended" => return urls,
                _ => {}
            }
        }
    }
}

/// A site with something of everything, for the examples of `docs/API.md`.
fn varied(addr: SocketAddr, other: SocketAddr, gone: bool) -> HashMap<&'static str, Reply> {
    let links = format!(
        "<a href=\"/old\">Old</a><a href=\"/lost\">Lost</a><a href=\"/about\">About</a>\
         <a href=\"/private\">Private</a><a href=\"/gone\">Gone</a><a href=\"/cut\">Cut</a><a href=\"/odd\">Odd</a><img src=\"/a.png\">\
         <a href=\"http://localhost:{}/\">Elsewhere</a><a href=\"/about\"><img src=\"/b.png\"></a>",
        other.port()
    );
    let head = "<link rel=\"stylesheet\" href=\"/site.css\"><link rel=\"canonical\" href=\"/\">\
                <link rel=\"alternate\" hreflang=\"en\" href=\"/\">\
                <link rel=\"alternate\" hreflang=\"es\" href=\"/about\">\
                <meta property=\"og:title\" content=\"Example\">\
                <script type=\"application/ld+json\">{\"@context\": \"https://schema.org\", \
                \"@type\": \"Organization\", \"name\": \"A\"}</script>";
    let robots = format!("User-agent: *\nDisallow: /private\nSitemap: http://{addr}/sitemap.xml\n");
    let sitemap = format!(
        "<?xml version=\"1.0\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\
         <url><loc>http://{addr}/</loc></url><url><loc>http://{addr}/alone</loc></url></urlset>"
    );
    let about = "<h2>Who we are</h2><p>We sell fruit.</p><a href=\"/\">Start</a>";
    let hidden = "<meta name=\"robots\" content=\"noindex\">";
    let mut routes = HashMap::from([
        ("/", html("Fruit and vegetables to your door", head, &links)),
        ("/about", html("About", "", about)),
        ("/alone", html("Alone", hidden, "Nobody links here")),
        ("/old", Reply::Redirect(301, "/about")),
        (
            "/cut",
            Reply::Cut("200 OK\r\nContent-Type: text/html".into(), "Half".into()),
        ),
        ("/robots.txt", Reply::Body("text/plain", robots)),
        ("/sitemap.xml", Reply::Body("application/xml", sitemap)),
        ("/site.css", Reply::Body("text/css", "body {}".into())),
    ]);
    let long = "x".repeat(700);
    let odd = format!(
        "<html><head><title>{long}</title><title>B</title><link rel=\"canonical\" href=\"/\">\
         <link rel=\"canonical\" href=\"/about\"><meta http-equiv=\"refresh\" content=\"5;url=/\">\
         <meta name=\"description\" content=\"{long}\"><meta name=\"description\" content=\"B\">\
         <script type=\"application/ld+json\">{{</script></head><body>{}</body></html>",
        "<h1>A</h1>".repeat(30)
    );
    let head = "200 OK\r\nContent-Type: text/html\r\nContent-Encoding: gzip\r\nCache-Control: no-cache\r\n\
                X-Robots-Tag: noarchive\r\nLink: </>; rel=\"canonical\"";
    let mut packed = flate2::write::GzEncoder::new(Vec::new(), Default::default());
    std::io::Write::write_all(&mut packed, odd.as_bytes()).unwrap();
    routes.insert("/odd", Reply::Bytes(head.into(), packed.finish().unwrap()));
    if !gone {
        routes.insert("/gone", html("Still here", "", "For now"));
    }
    routes
}

/// A start page with links to `n` others.
fn many(n: usize) -> HashMap<&'static str, Reply> {
    let mut routes = HashMap::new();
    let mut links = String::new();
    for i in 0..n {
        let path: &'static str = format!("/page-{i}").leak();
        links.push_str(&format!("<a href=\"{path}\">Page {i}</a>"));
        routes.insert(path, html(&format!("Page {i}"), "", "Some text"));
    }
    routes.insert("/", html("Start", "", &links));
    routes
}

async fn small() -> Site {
    serve(|_| many(5)).await
}

/// One that never ends: each page takes `wait`.
async fn slow() -> Site {
    serve_unevenly(400, |_| many(300)).await
}

fn everything_in(dir: &Path) -> String {
    let mut all = String::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            all.push_str(&everything_in(&path));
        } else if let Ok(bytes) = fs::read(&path) {
            let mut text = Vec::new();
            let unpacked = std::io::Read::read_to_end(
                &mut flate2::read::GzDecoder::new(&bytes[..]),
                &mut text,
            );
            let text = if unpacked.is_ok() { text } else { bytes };
            all.push_str(&String::from_utf8_lossy(&text));
        }
    }
    all
}

// ------------------------------------------------------------- the whole path

#[tokio::test]
async fn from_the_start_to_the_recycle_bin() {
    let site = small().await;
    let app = app("path").await;
    let list = app.get("/api/crawls").await;
    assert_eq!(list["crawls"], json!([]));

    // What will be done, and doing it.
    let asked = json!({"address": site.url("/"), "max_urls": 50, "skip": ["page-4"]});
    let told = app.post("/api/check", asked.clone()).await;
    assert_eq!(told["address"], site.url("/"));
    assert!(told["command"].as_str().unwrap().contains("--max-pages 50"));
    let config = Path::new(told["config_path"].as_str().unwrap());
    assert!(config.starts_with(&app.dir) && config.ends_with("crawlroad.toml"));
    assert_eq!(site.hits("/"), 0, "checking does not ask for anything");

    let job = app.start(asked.clone()).await;
    let mut stream = app.stream(&job, 0).await;
    let now = stream.next().await.unwrap();
    assert_eq!(
        (&now["type"], &now["job"]["id"]),
        (&json!("now"), &json!(job))
    );
    assert_eq!(now["job"]["address"], site.url("/"));
    let mut rows = Vec::new();
    let outcome = loop {
        let message = stream.next().await.unwrap();
        match message["type"].as_str().unwrap() {
            "urls" => {
                assert_eq!(message["from"], rows.len());
                rows.extend(message["rows"].as_array().unwrap().clone());
            }
            "ended" => break message["outcome"].clone(),
            _ => {}
        }
    };
    assert_eq!(rows[0]["u"], site.url("/"));
    assert_eq!(
        (&rows[0]["s"], &rows[0]["t"]),
        (&json!(200), &json!("Start"))
    );
    let page = rows.iter().find(|r| r["u"] == site.url("/page-1")).unwrap();
    assert_eq!((&page["by"], &page["d"]), (&json!(0), &json!(1)));
    assert!(!rows.iter().any(|r| r["u"] == site.url("/page-4")));

    // Read it.
    let first = outcome["crawl"].as_str().unwrap().to_string();
    let data = app.get(&format!("/api/crawls/{first}/data?lang=es")).await;
    let has = |url: &str| data["pages"].to_string().contains(url);
    assert!(has(&site.url("/page-1")) && !has(&site.url("/page-4")));
    let english = app.get(&format!("/api/crawls/{first}/data")).await;
    assert_eq!(data["pages"], english["pages"]);
    assert_ne!(data["rules"], english["rules"]);
    let not_run = data["not_run"].as_array().unwrap();
    let external = json!([
        "broken-external-link",
        "warning",
        "Enlace externo que da error"
    ]);
    assert!(not_run.contains(&external), "{not_run:?}");

    // Compare it with the next one, that is worse. It has to be of another
    // second, or it would be the same crawl.
    tokio::time::sleep(Duration::from_millis(1100)).await;
    let mut routes = many(5);
    routes.remove("/page-1");
    site.becomes(routes);
    let second = app.kept(asked).await;
    let changes = app.get(&format!("/api/crawls/{second}/changes")).await;
    assert!(changes.to_string().contains("broken-page"), "{changes}");
    let same = app
        .get(&format!("/api/crawls/{second}/changes?since={first}"))
        .await;
    assert_eq!(changes, same);
    let path = format!("/api/crawls/{first}/changes");
    let none = app.refused(Method::GET, &path, Value::Null).await;
    assert_eq!(none, (422, "nothing_before".into()));

    // The comparison comes by itself to the list.
    let limit = Instant::now() + Duration::from_secs(20);
    let list = loop {
        let list = app.get("/api/crawls").await;
        if !list["crawls"][0]["change"].is_null() {
            break list;
        }
        assert!(Instant::now() < limit, "{list}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    let last = &list["crawls"][0];
    assert_eq!(
        (&last["id"], &last["previous"]),
        (&json!(second), &json!(first))
    );
    assert_eq!(last["change"]["verdict"], "worse");
    // What repeats it is what was asked for.
    let mut again = last["again"]["options"].clone();
    let told_again = app.post("/api/check", again.take()).await;
    assert_eq!(told_again["settings"], told["settings"]);

    // Looked at, and a note.
    let path = format!("/api/crawls/{second}");
    let edit = json!({"note": "After the move", "looked_at": {"broken-page": true}});
    let (status, notes) = app.send(Method::PATCH, &path, edit).await;
    assert_eq!(status, 200);
    assert_eq!(
        notes,
        json!({"note": "After the move", "looked_at": ["broken-page"]})
    );
    let edit = json!({"looked_at": {"not-a-rule": true}});
    let wrong = app.refused(Method::PATCH, &path, edit).await;
    assert_eq!(wrong, (422, "unknown_rule".into()));

    // Hand it over.
    for (file, lang, kind, has) in [
        ("report", "en", "text/html", "lang=\"en\""),
        ("report", "es", "text/html", "lang=\"es\""),
        ("changes", "es", "text/html", "lang=\"es\""),
        ("pages", "en", "text/csv", "/page-2"),
        ("links", "en", "text/csv", "/page-2"),
        ("issues", "en", "text/csv", "broken-page"),
        ("changes_table", "en", "text/csv", "broken-page"),
        ("crawl", "en", "application/json", "\"format\""),
    ] {
        let asked = json!({"crawl": second, "file": file, "lang": lang});
        let link = app.link(asked).await;
        let answer = app.open(link["url"].as_str().unwrap()).await;
        assert_eq!(answer.status(), 200, "{file}");
        let header = |name: &str| answer.headers()[name].to_str().unwrap().to_string();
        assert!(header("content-type").starts_with(kind), "{file}");
        let how = header("content-disposition");
        assert_eq!(how.starts_with("inline"), kind == "text/html", "{how}");
        assert!(answer.text().await.unwrap().contains(has), "{file} {lang}");
        let answer = app.open(link["save"].as_str().unwrap()).await;
        let how = answer.headers()["content-disposition"].to_str().unwrap();
        assert!(how.starts_with("attachment; filename=\"127.0.0.1"), "{how}");
    }
    let asked = json!({"crawl": second, "file": "extracted"});
    let none = app.refused(Method::POST, "/api/files", asked).await;
    assert_eq!(none, (422, "nothing_extracted".into()));

    // Take it out, delete it and add it again.
    let link = app.link(json!({"crawl": first, "file": "crawl"})).await;
    let url = link["url"].as_str().unwrap();
    let bytes = app.open(url).await.bytes().await.unwrap();
    let path = format!("/api/crawls/{first}");
    let (status, _) = app.send(Method::DELETE, &path, Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(fs::read_dir(app.dir.join("crawls.bin")).unwrap().count(), 1);
    let gone = app.refused(Method::DELETE, &path, Value::Null).await;
    assert_eq!(gone, (404, "no_crawl".into()));
    assert_eq!(app.open(url).await.status(), 404, "its files go with it");
    let add = || async {
        let request = app.request(Method::POST, "/api/crawls");
        let request = request.header("content-type", "application/octet-stream");
        read(request.body(bytes.clone()).send().await.unwrap()).await
    };
    assert_eq!(add().await.0, 200);
    let (status, twice) = add().await;
    assert_eq!(
        (status.as_u16(), &twice["error"]["code"]),
        (409, &json!("already_kept"))
    );
    assert_eq!(
        app.get("/api/crawls").await["crawls"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    app.close().await;
}

#[tokio::test]
async fn without_a_recycle_bin_it_asks() {
    let site = small().await;
    let app = app_with("no-bin", pace(), no_bin).await;
    let id = app.kept(json!({"address": site.url("/")})).await;
    let path = format!("/api/crawls/{id}");
    let refused = app.refused(Method::DELETE, &path, Value::Null).await;
    assert_eq!(refused, (409, "not_recycled".into()));
    app.get(&format!("{path}/data")).await;
    let (status, _) = app
        .send(Method::DELETE, &format!("{path}?forever=yes"), Value::Null)
        .await;
    assert_eq!(status, 200);
    assert_eq!(app.get("/api/crawls").await["crawls"], json!([]));
    app.close().await;
}

/// What the page cannot know before trying.
#[tokio::test]
async fn a_site_that_does_not_let_it_in() {
    let app = app("shut").await;
    let nobody = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap()
    };
    let site = serve(|_| {
        HashMap::from([
            (
                "/no",
                Reply::Raw(
                    "403 Forbidden\r\nContent-Type: text/html".into(),
                    String::new(),
                ),
            ),
            ("/text", Reply::Body("text/plain", "Hello".into())),
            ("/away", Reply::Redirect(302, "http://127.0.0.2:9/")),
        ])
    })
    .await;
    let closed = serve(|_| {
        let robots = "User-agent: *\nDisallow: /\n".to_string();
        HashMap::from([("/robots.txt", Reply::Body("text/plain", robots))])
    })
    .await;
    for (url, why) in [
        (format!("http://{nobody}/"), "refused"),
        (site.url("/no"), "status"),
        (site.url("/text"), "not_a_page"),
        (site.url("/away"), "elsewhere"),
        (closed.url("/"), "robots"),
    ] {
        let outcome = app.crawl(json!({"address": url, "resources": false})).await;
        assert_eq!(
            (&outcome["kind"], &outcome["why"]),
            (&json!("shut"), &json!(why)),
            "{outcome}"
        );
    }
    assert_eq!(
        app.get("/api/crawls").await["crawls"],
        json!([]),
        "nothing is kept"
    );
    app.close().await;
}

// ---------------------------------------------------------------- the stream

#[tokio::test]
async fn a_page_can_come_late_and_come_back() {
    let site = serve_unevenly(60, |_| many(120)).await;
    let app = app("late").await;
    let job = app.start(json!({"address": site.url("/")})).await;

    // One that goes away in the middle and comes back from where it was.
    let mut first = app.stream(&job, 0).await;
    let mut urls = Vec::new();
    while urls.len() < 20 {
        let message = first.until("urls").await;
        let rows = message["rows"].as_array().unwrap();
        urls.extend(rows.iter().map(|r| r["u"].as_str().unwrap().to_string()));
    }
    drop(first);
    let mut back = app.stream(&job, urls.len()).await;
    let now = back.next().await.unwrap();
    assert_eq!(now["job"]["from"], urls.len());
    urls.extend(back.urls().await);

    // Another one that comes when it has ended, and one with a past that is not
    // of this crawl.
    let all = app.stream("", 0).await.urls().await;
    assert_eq!(urls, all);
    assert_eq!(all.len(), 121);
    let mut lost = app.stream("another", 50).await;
    assert_eq!(lost.next().await.unwrap()["job"]["from"], 0);
    assert_eq!(lost.urls().await, all);
    let mut ahead = app.stream(&job, 9999).await;
    assert_eq!(ahead.next().await.unwrap()["job"]["from"], 121);
    app.close().await;
}

/// Send a request by hand, and say nothing else.
async fn by_hand(app: &App, request: &str) -> TcpStream {
    let addr = app.base.strip_prefix("http://").unwrap().parse().unwrap();
    let socket = TcpSocket::new_v4().unwrap();
    socket.set_recv_buffer_size(4096).unwrap();
    let mut stream = socket.connect(addr).await.unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    stream
}

#[tokio::test]
async fn a_page_that_does_not_read_slows_nothing_down() {
    // Long addresses, so that they do not fit in what the system keeps.
    let site = serve(|_| {
        let mut routes = many(0);
        let mut links = String::new();
        for i in 0..1500 {
            let path: &'static str = format!("/{i}?{}", "x".repeat(4000)).leak();
            links.push_str(&format!("<a href=\"{path}\">Page</a>"));
            routes.insert(path, Reply::Body("text/plain", String::new()));
        }
        routes.insert("/", html("A", "", &links));
        routes
    })
    .await;
    let quick = Pace {
        patience: Duration::from_secs(1),
        ..pace()
    };
    let app = app_with("slow-page", quick, bin).await;
    let host = app.base.strip_prefix("http://").unwrap();
    let request = format!(
        "GET /api/stream HTTP/1.1\r\nConnection: close\r\nHost: {host}\r\nAuthorization: Bearer {}\r\n\r\n",
        app.key
    );
    let mut asleep = Vec::new();
    for _ in 0..5 {
        asleep.push(by_hand(&app, &request).await);
    }
    let asked = json!({"address": site.url("/"), "max_urls": 2000, "at_once": 30});
    let job = app.start(asked).await;
    let mut awake = app.stream(&job, 0).await;
    assert_eq!(awake.urls().await.len(), 1501);

    // And they were let go: what they got is not the whole of it.
    tokio::time::sleep(Duration::from_secs(2)).await;
    for mut page in asleep {
        let mut got = Vec::new();
        let end = page.read_to_end(&mut got);
        let end = tokio::time::timeout(Duration::from_secs(10), end).await;
        let _ = end.expect("it is closed");
        assert!(
            !String::from_utf8_lossy(&got).contains("\"ended\""),
            "{}",
            got.len()
        );
    }
    app.close().await;
}

#[tokio::test]
async fn it_says_that_it_is_there() {
    let quick = Pace {
        turn: Duration::from_millis(600),
        ..pace()
    };
    let app = app_with("beat", quick, bin).await;
    let mut stream = app.stream("", 0).await;
    assert_eq!(stream.next().await.unwrap()["job"], Value::Null);
    stream.until("beat").await;
    // Something changes from another page.
    let site = small().await;
    let other = app.start(json!({"address": site.url("/")})).await;
    assert_eq!(stream.until("now").await["job"]["id"], json!(other));
    stream.until("ended").await;
    stream.until("crawls").await;
    // The turn of another page.
    stream.until("again").await;
    assert_eq!(stream.next().await, None);
    let mut stream = app.stream("", 0).await;
    app.closer.close();
    stream.until("closing").await;
    assert_eq!(stream.next().await, None);
    app.task.await.unwrap();
}

// ------------------------------------------------------------------ stopping

#[tokio::test]
async fn a_crawl_is_stopped_and_kept_or_thrown_away() {
    let site = slow().await;
    let app = app("stop").await;
    let asked = json!({"address": site.url("/"), "at_once": 3});
    for keep in [true, false] {
        let job = app.start(asked.clone()).await;
        let mut stream = app.stream(&job, 0).await;
        stream.until("urls").await;
        let wrong = app.refused(
            Method::POST,
            "/api/job/stop",
            json!({"job": "x", "keep": true}),
        );
        assert_eq!(wrong.await, (409, "not_crawling".into()));
        app.post("/api/job/stop", json!({"job": job, "keep": keep}))
            .await;
        let outcome = stream.until("ended").await["outcome"].clone();
        let crawls = app.get("/api/crawls").await["crawls"].clone();
        assert_eq!(crawls.as_array().unwrap().len(), 1, "only the first one");
        if keep {
            assert_eq!(outcome["kind"], "kept");
            assert_eq!(crawls[0]["interrupted"], true);
        } else {
            assert_eq!(outcome, json!({"kind": "thrown_away"}));
        }
        let ended = app.refused(
            Method::POST,
            "/api/job/stop",
            json!({"job": job, "keep": true}),
        );
        assert_eq!(ended.await, (409, "not_crawling".into()));
    }
    app.close().await;
}

/// Before the first answer there is nothing to keep.
#[tokio::test]
async fn a_site_that_says_nothing_can_be_stopped() {
    let silent = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", silent.local_addr().unwrap());
    let app = app("silent").await;
    let job = app.start(json!({"address": url})).await;
    let began = Instant::now();
    app.post("/api/job/stop", json!({"job": job, "keep": true}))
        .await;
    let outcome = app.stream(&job, 0).await.until("ended").await["outcome"].clone();
    assert_eq!(outcome, json!({"kind": "thrown_away"}));
    assert!(began.elapsed() < Duration::from_secs(5));
    app.close().await;
}

#[tokio::test]
async fn one_crawl_at_a_time() {
    let site = slow().await;
    let app = app("two").await;
    let asked = json!({"address": site.url("/")});
    let both = tokio::join!(
        app.send(Method::POST, "/api/job", asked.clone()),
        app.send(Method::POST, "/api/job", asked.clone()),
    );
    let mut both = [both.0, both.1];
    both.sort_by_key(|(status, _)| *status);
    let [(ok, first), (no, second)] = both;
    assert_eq!((ok.as_u16(), no.as_u16()), (200, 409));
    assert_eq!(second["error"]["code"], "crawling");
    assert_eq!(second["error"]["job"], first["job"]);
    // Nor does the program close without saying what to do with it.
    let quit = app.refused(Method::POST, "/api/quit", json!({})).await;
    assert_eq!(quit, (409, "crawling".into()));
    let mut stream = app.stream("", 0).await;
    stream.until("urls").await;
    app.post("/api/quit", json!({"crawl": "keep"})).await;
    let late = app.refused(Method::POST, "/api/job", asked).await;
    assert_eq!(late.0 / 100, if late.1 == "closing" { 5 } else { 4 });
    assert_eq!(stream.until("ended").await["outcome"]["kind"], "kept");
    stream.until("closing").await;
    app.task.await.unwrap();
    let kept = Kept::new(app.dir.join("crawls")).list().unwrap();
    assert_eq!(kept.crawls.len(), 1);
}

/// Nobody is looking: the crawl goes on, and so does the program.
#[tokio::test]
async fn closing_the_page_stops_nothing() {
    let site = serve_unevenly(60, |_| many(60)).await;
    let app = app("alone").await;
    let job = app.start(json!({"address": site.url("/")})).await;
    let mut stream = app.stream(&job, 0).await;
    stream.until("urls").await;
    drop(stream);
    let limit = Instant::now() + Duration::from_secs(20);
    while app.closer.is_crawling() {
        assert!(Instant::now() < limit);
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(site.hits("/page-59"), 1);
    assert_eq!(
        app.get("/api/crawls").await["crawls"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    app.close().await;
}

// ------------------------------------------------------------------ security

/// The status of a request written by hand, and the code of its error.
async fn attack(app: &App, first: &str, headers: &[(&str, &str)], body: &str) -> (u16, String) {
    let mut request = format!("{first} HTTP/1.1\r\nConnection: close\r\n");
    for (name, value) in headers {
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    request.push_str(&format!("Content-Length: {}\r\n\r\n{body}", body.len()));
    let mut stream = by_hand(app, &request).await;
    let mut answer = Vec::new();
    let _ = stream.read_to_end(&mut answer).await;
    let answer = String::from_utf8_lossy(&answer).into_owned();
    let status = answer.split(' ').nth(1).and_then(|s| s.parse().ok());
    let lower = answer.to_lowercase();
    assert!(!lower.contains("access-control-"), "{answer}");
    let code = answer.split("\"code\":\"").nth(1).unwrap_or_default();
    let code = code.split('"').next().unwrap_or_default().to_string();
    (status.unwrap_or(0), code)
}

#[tokio::test]
async fn only_its_own_pages_are_listened_to() {
    let app = app("attacks").await;
    let host = app.base.strip_prefix("http://").unwrap().to_string();
    let port = host.split(':').nth(1).unwrap().to_string();
    let key = format!("Bearer {}", app.key);
    let own: [(&str, &str); 2] = [("Host", &host), ("Authorization", &key)];
    let with = |more: &[(&'static str, &'static str)]| [&own[..], more].concat();
    let ok = (200, String::new());
    let list = "GET /api/crawls";
    assert_eq!(attack(&app, list, &own, "").await, ok);

    // Another name for this computer: DNS rebinding.
    let localhost = format!("localhost:{port}");
    let rebound = format!("evil.example:{port}");
    let refused = (421, "wrong_address".to_string());
    for name in ["evil.example", "127.0.0.1", "", &localhost, &rebound] {
        for first in [list, "GET /", "GET /main.js", "POST /api/enter"] {
            let headers = [("Host", name), ("Authorization", &key)];
            assert_eq!(
                attack(&app, first, &headers, "").await,
                refused,
                "{first} {name}"
            );
        }
    }
    let twice = [
        ("Host", &*host),
        ("Host", "evil.example"),
        ("Authorization", &key),
    ];
    assert_eq!(attack(&app, list, &twice, "").await, refused);
    let whole = format!("GET http://evil.example:{port}/api/crawls");
    assert_eq!(attack(&app, &whole, &own, "").await, refused);

    // Another page, even with the key.
    let refused = (403, "foreign_page".to_string());
    for more in [
        ("Origin", "https://evil.example"),
        ("Origin", "http://localhost:4200"),
        ("Origin", "null"),
        ("Origin", ""),
        ("Sec-Fetch-Site", "cross-site"),
        ("Sec-Fetch-Site", "same-site"),
    ] {
        for first in [list, "POST /api/enter", "POST /api/quit", "GET /main.js"] {
            assert_eq!(
                attack(&app, first, &with(&[more]), "").await,
                refused,
                "{first} {more:?}"
            );
        }
    }
    let framed = [
        ("Sec-Fetch-Site", "cross-site"),
        ("Sec-Fetch-Mode", "navigate"),
        ("Sec-Fetch-Dest", "iframe"),
    ];
    assert_eq!(attack(&app, "GET /", &with(&framed), "").await, refused);
    // A link that somebody follows brings a page without the key.
    let visit = [framed[0], framed[1], ("Sec-Fetch-Dest", "document")];
    assert_eq!(attack(&app, "GET /", &with(&visit), "").await, ok);
    assert_eq!(attack(&app, list, &with(&visit), "").await, refused);
    let own_page = [("Sec-Fetch-Site", "same-origin")];
    assert_eq!(attack(&app, list, &with(&own_page), "").await, ok);

    // Without the key, or with one that is not.
    let refused = (401, "no_key".to_string());
    let almost = format!("{}x", &key[..key.len() - 1]);
    for given in ["", "Bearer ", "Bearer x", &almost, &app.key] {
        for first in [
            list,
            "GET /api/about",
            "GET /api/stream",
            "POST /api/job",
            "POST /api/ticket",
            "POST /api/quit",
            "DELETE /api/crawls/0123456789abcdef",
            "GET /api/nothing",
        ] {
            let headers = [("Host", &*host), ("Authorization", given)];
            assert_eq!(
                attack(&app, first, &headers, "").await,
                refused,
                "{first} {given}"
            );
        }
    }
    let in_url = format!("GET /api/crawls?key={}", app.key);
    let cookie = format!("key={}", app.key);
    let headers = [("Host", &*host), ("Cookie", &cookie)];
    assert_eq!(attack(&app, &in_url, &headers, "").await, refused);

    // Nothing is changed with GET, and nobody is given permission.
    let refused = (405, "wrong_method".to_string());
    for first in [
        "GET /api/job",
        "GET /api/job/stop",
        "GET /api/quit",
        "GET /api/files",
        "GET /api/enter",
        "GET /api/ticket",
        "GET /api/check",
        "GET /api/crawls/0123456789abcdef",
        "HEAD /api/crawls",
        "OPTIONS /api/crawls",
        "OPTIONS /",
        "POST /",
        "PUT /api/crawls/0123456789abcdef",
        "DELETE /files/a/b",
    ] {
        let (status, code) = attack(&app, first, &own, "").await;
        assert_eq!(status, refused.0, "{first}");
        assert!(code == refused.1 || first.starts_with("HEAD"), "{first}");
    }

    // What a form can send without asking first.
    for kind in [
        "text/plain",
        "application/x-www-form-urlencoded",
        "multipart/form-data",
    ] {
        let headers = with(&[("Content-Type", kind)]);
        let answer = attack(&app, "POST /api/job", &headers, "{\"address\":\"a.com\"}").await;
        assert_eq!(answer, (415, "wrong_type".into()));
    }
    assert!(!app.closer.is_crawling());

    // More than what fits, without sending it.
    let request = format!(
        "POST /api/job HTTP/1.1\r\nHost: {host}\r\nAuthorization: {key}\r\n\
         Content-Type: application/json\r\nContent-Length: 99999999999\r\n\r\n"
    );
    let mut stream = by_hand(&app, &request).await;
    let mut answer = [0; 12];
    stream.read_exact(&mut answer).await.unwrap();
    assert_eq!(&answer, b"HTTP/1.1 413");
    app.close().await;
}

#[tokio::test]
async fn a_path_is_never_the_one_of_a_file() {
    let app = app("paths").await;
    fs::write(app.dir.join("private.txt"), SECRET).unwrap();
    fs::write(app.dir.join("crawls/private.csv"), SECRET).unwrap();
    let host = app.base.strip_prefix("http://").unwrap().to_string();
    let key = format!("Bearer {}", app.key);
    let own = [("Host", &*host), ("Authorization", &key)];
    let absolute = app.dir.join("private.txt");
    let absolute = absolute.to_string_lossy().replace('\\', "/");
    for path in [
        "/../private.txt",
        "/..%2fprivate.txt",
        "/files/../private.txt",
        "/files/..%2f..%2fprivate.txt",
        "/files/../../private.txt/report.html",
        "/files/x/report.html",
        "/files//report.html",
        "/files",
        "/private.csv",
        "/crawls/private.csv",
        "/..\\private.txt",
        &format!("/{absolute}"),
        &format!("/files/{absolute}"),
    ] {
        let (status, _) = attack(&app, &format!("GET {path}"), &own, "").await;
        assert!(matches!(status, 400 | 404), "{path}: {status}");
    }
    for id in [
        "..",
        "%2e%2e",
        "..%2f..",
        "private.csv",
        "0123456789abcdef",
        "",
    ] {
        for (first, rest) in [
            ("GET", "/data"),
            ("GET", "/changes"),
            ("DELETE", "?forever=yes"),
        ] {
            let first = format!("{first} /api/crawls/{id}{rest}");
            assert_eq!(attack(&app, &first, &own, "").await.0, 404, "{first}");
        }
        let (status, _) = app
            .send(
                Method::POST,
                "/api/files",
                json!({"crawl": id, "file": "pages"}),
            )
            .await;
        assert_eq!(status, 404);
    }
    for file in ["../private.txt", "private.csv", "", "report.html"] {
        let wrong = app.refused(
            Method::POST,
            "/api/files",
            json!({"crawl": "x", "file": file}),
        );
        assert_eq!(wrong.await, (422, "bad_value".into()));
    }
    assert!(app.dir.join("private.txt").is_file());
    assert!(app.dir.join("crawls/private.csv").is_file());
    app.close().await;
}

/// To open a folder is an order to the computer: there is one, and nobody says
/// which.
#[tokio::test]
async fn it_only_opens_its_own_folder() {
    let app = app("open-folder").await;
    let path = "/api/open-folder";
    let list = app.dir.join("crawls.opened");
    let elsewhere = app.dir.to_string_lossy().into_owned();
    for asked in [
        json!({"folder": elsewhere}),
        json!({"path": ".."}),
        json!({"crawl": "../.."}),
    ] {
        let refused = app.refused(Method::POST, path, asked.clone()).await;
        assert_eq!(refused, (400, "bad_request".into()), "{asked}");
    }
    let host = app.base.strip_prefix("http://").unwrap().to_string();
    let key = format!("Bearer {}", app.key);
    let kind = ("Content-Type", "application/json");
    let post = format!("POST {path}");
    for (first, headers, wanted) in [
        (&*post, vec![("Host", &*host), kind], 401),
        (
            &post,
            vec![
                ("Host", &host),
                kind,
                ("Authorization", &key),
                ("Origin", "https://evil.example"),
            ],
            403,
        ),
        (
            &post,
            vec![
                ("Host", &host),
                ("Content-Type", "text/plain"),
                ("Authorization", &key),
            ],
            415,
        ),
        (
            "GET /api/open-folder",
            vec![("Host", &*host), ("Authorization", &key)],
            405,
        ),
    ] {
        let (status, _) = attack(&app, first, &headers, "{}").await;
        assert_eq!(status, wanted, "{first} {headers:?}");
    }
    assert!(!list.exists());

    let done = app.post(path, json!({})).await;
    assert_eq!(done, json!({"opened": true}));
    let root = app.dir.join("crawls");
    assert_eq!(
        fs::read_to_string(list).unwrap(),
        format!("{}\n", root.display())
    );
    app.close().await;
}

/// The same rules as `--save-sitemap`: half a site has none.
#[tokio::test]
async fn a_sitemap_comes_from_a_whole_site() {
    let site = small().await;
    let app = app("sitemap").await;
    let whole = app.kept(json!({"address": site.url("/")})).await;
    let link = app.link(json!({"crawl": whole, "file": "sitemap"})).await;
    let url = link["url"].as_str().unwrap();
    assert!(url.ends_with("/sitemap.xml"), "{link}");
    let answer = app.open(url).await;
    let header = |name| answer.headers()[name].to_str().unwrap().to_string();
    assert_eq!(header("content-type"), "application/xml; charset=utf-8");
    assert!(header("content-disposition").starts_with("attachment; "));
    let text = answer.text().await.unwrap();
    let home = format!("<loc>{}</loc>", site.url("/"));
    assert!(text.starts_with("<?xml ") && text.contains(&home), "{text}");

    for other in [
        json!({"address": site.url("/"), "max_urls": 1}),
        json!({"address": site.url("/"), "max_depth": 1}),
        json!({"address": site.url("/"), "what": "list", "list": "/"}),
    ] {
        let id = app.kept(other.clone()).await;
        let asked = json!({"crawl": id, "file": "sitemap"});
        let refused = app.refused(Method::POST, "/api/files", asked).await;
        assert_eq!(refused, (422, "no_sitemap".into()), "{other}");
    }
    app.close().await;
}

/// Each ticket is for one page. If it comes twice, somebody has read it.
#[tokio::test]
async fn a_ticket_that_somebody_else_uses() {
    let app = app("ticket").await;
    let ticket = app.post("/api/ticket", Value::Null).await;
    let enter = |key: &str| {
        let request = app.http.post(format!("{}/api/enter", app.base));
        let request = request.header("content-type", "application/json");
        let request = request.bearer_auth(key).body(ticket.to_string());
        async { read(request.send().await.unwrap()).await }
    };
    let (_, first) = enter("").await;
    let key = first["key"].as_str().unwrap();
    assert_eq!(enter(key).await, (StatusCode::OK, first.clone()));
    let (status, thief) = enter("").await;
    assert_eq!(
        (status.as_u16(), &thief["error"]["code"]),
        (401, &json!("ticket_used"))
    );
    let request = app
        .http
        .get(format!("{}/api/about", app.base))
        .bearer_auth(key);
    assert_eq!(request.send().await.unwrap().status(), 401);
    app.get("/api/about").await;
    app.close().await;
}

#[tokio::test]
async fn what_is_private_is_not_told_nor_written() {
    let site = small().await;
    let app = app("private").await;
    let address = site
        .url("/")
        .replace("http://", &format!("http://ana:{SECRET}@"));
    let headers = format!("X-Key: {SECRET}\nCookie: session={SECRET}");
    let asked = json!({"address": address, "headers": headers});
    let mut told = app.post("/api/check", asked.clone()).await.to_string();
    let job = app.start(asked).await;
    let mut stream = app.stream(&job, 0).await;
    let id = loop {
        let message = stream.next().await.unwrap();
        told.push_str(&message.to_string());
        if message["type"] == "ended" {
            break message["outcome"]["crawl"].as_str().unwrap().to_string();
        }
    };
    assert!(
        site.requests()
            .iter()
            .all(|r| r.contains(&format!("session={SECRET}")))
    );
    told.push_str(&app.get("/api/crawls").await.to_string());
    told.push_str(&app.get(&format!("/api/crawls/{id}/data")).await.to_string());
    for file in ["report", "crawl", "pages", "links", "issues"] {
        let link = app.link(json!({"crawl": id, "file": file})).await;
        let answer = app.open(link["url"].as_str().unwrap()).await;
        told.push_str(&answer.text().await.unwrap());
    }
    // Two passwords, so it is refused.
    let headers = format!("Authorization: {SECRET}");
    let asked = json!({"address": address, "headers": headers});
    let (status, error) = app.send(Method::POST, "/api/job", asked).await;
    assert_eq!(
        (status.as_u16(), &error["error"]["code"]),
        (422, &json!("two_passwords"))
    );
    told.push_str(&error.to_string());
    told.push_str(&everything_in(&app.dir));
    assert!(!told.contains(SECRET) && !told.contains("ana:"));
    let again = &app.get("/api/crawls").await["crawls"][0]["again"];
    assert_eq!(again["missing"], json!(["password", "headers"]));
    assert_eq!(again["headers"], json!(["X-Key", "Cookie"]));
    app.close().await;
}

/// What a site writes goes to its report, that is a page of this same address.
#[tokio::test]
async fn a_hostile_site_does_not_get_to_the_application() {
    let hostile = "</script><script src=/main.js></script><img src=x onerror=alert(1)>";
    let site = serve(|_| {
        let escaped = hostile.replace('<', "&lt;");
        HashMap::from([("/", html(&escaped, "", "<a href=\"/a\">A</a>"))])
    })
    .await;
    let app = app("hostile").await;
    let asked = json!({"address": site.url("/")});
    app.kept(asked.clone()).await;
    let id = app.kept(asked).await;
    let list = app
        .request(Method::GET, "/api/crawls")
        .send()
        .await
        .unwrap();
    assert_eq!(list.headers()["content-type"], "application/json");
    for file in ["report", "changes"] {
        let link = app.link(json!({"crawl": id, "file": file})).await;
        let answer = app.open(link["url"].as_str().unwrap()).await;
        let headers = answer.headers().clone();
        let policy = headers["content-security-policy"].to_str().unwrap();
        // Of nobody's origin, and without a way to ask this program for anything.
        assert!(policy.starts_with("sandbox allow-scripts "), "{policy}");
        for word in ["allow-same-origin", "allow-top-navigation", "allow-forms"] {
            assert!(!policy.contains(word), "{policy}");
        }
        assert!(policy.contains("default-src 'none'") && !policy.contains("connect-src"));
        assert_eq!(headers["referrer-policy"], "no-referrer");
        let page = answer.text().await.unwrap();
        assert!(
            !page.contains(hostile) && !page.contains("<img src=x"),
            "{file}"
        );
        // Another site does not read it, even with the address.
        let url = format!("{}{}", app.base, link["url"].as_str().unwrap());
        let foreign = app.http.get(&url).header("sec-fetch-site", "cross-site");
        assert_eq!(foreign.send().await.unwrap().status(), 403);
        // Reloading it, that is how its browser sends it, does. A frame does not.
        for (dest, status) in [("document", 200), ("iframe", 403)] {
            let again = app.http.get(&url).header("sec-fetch-site", "cross-site");
            let again = again.header("sec-fetch-mode", "navigate");
            let again = again.header("sec-fetch-dest", dest).send().await;
            assert_eq!(again.unwrap().status(), status, "{dest}");
        }
    }
    // Every answer, whatever it is, goes with the same guards.
    for path in ["/", "/main.js", "/any/screen", "/api/about", "/nothing.js"] {
        let answer = app.request(Method::GET, path).send().await.unwrap();
        for (name, value) in [
            ("x-content-type-options", "nosniff"),
            ("x-frame-options", "DENY"),
            ("cache-control", "no-store"),
            ("referrer-policy", "no-referrer"),
            ("cross-origin-resource-policy", "same-origin"),
        ] {
            assert_eq!(answer.headers()[name], value, "{path}");
        }
        let policy = answer.headers()["content-security-policy"]
            .to_str()
            .unwrap();
        assert!(policy.contains("script-src 'self'") && !policy.contains("unsafe"));
    }
    app.close().await;
}

/// What `npm run build` leaves in `src/server/page/`, whole, with nothing that
/// its policy would not let through.
#[tokio::test]
async fn the_application_comes_from_the_program() {
    let app = app("application").await;
    let page = app.get_text("/").await;
    assert_eq!(page, app.get_text("/crawl/any/map").await);
    for inline in ["<style", "style=\"", "<script>", "onload=", "<base"] {
        assert!(!page.contains(inline), "{inline}");
    }
    let own = Regex::new(r#"(?:src|href)="(/[^"]+)""#).unwrap();
    let mut files: Vec<String> = own.captures_iter(&page).map(|c| c[1].into()).collect();
    files.sort();
    assert_eq!(files, ["/main.js", "/styles.css"]);
    let style = app.get_text("/styles.css").await;
    let of_style = Regex::new(r#"url\(["']?([^"')]+)"#).unwrap();
    files.extend(of_style.captures_iter(&style).map(|c| c[1].to_string()));
    files.extend(["/licences.txt".into(), "/fonts/OFL.txt".into()]);
    assert_eq!(files.len(), 7, "{files:?}");
    for file in files {
        let answer = app.request(Method::GET, &file).send().await.unwrap();
        assert_eq!(answer.status(), 200, "{file}");
        let kind = answer.headers()["content-type"].to_str().unwrap();
        let expected = match file.rsplit('.').next().unwrap() {
            "js" => "text/javascript; charset=utf-8",
            "css" => "text/css; charset=utf-8",
            "woff2" => "font/woff2",
            _ => "text/plain; charset=utf-8",
        };
        assert_eq!(kind, expected, "{file}");
        assert!(!answer.bytes().await.unwrap().is_empty(), "{file}");
    }
    app.close().await;
}

// ------------------------------------------------------- folders and programs

#[tokio::test]
async fn damaged_folders_break_nothing() {
    let site = small().await;
    let app = app("damaged").await;
    let id = app.kept(json!({"address": site.url("/")})).await;
    let root = app.dir.join("crawls");
    let broken = root.join("example.com/2026-12-01 10.00.00");
    fs::create_dir_all(&broken).unwrap();
    fs::write(broken.join("crawl.json"), "{\"half").unwrap();
    fs::create_dir_all(root.join("holidays/photos")).unwrap();
    fs::write(root.join("holidays/photos/1.jpg"), "x").unwrap();
    let limit = Instant::now() + Duration::from_secs(20);
    // Somebody has to open it to know: with the next crawl.
    app.kept(json!({"address": site.url("/")})).await;
    let list = loop {
        let list = app.get("/api/crawls").await;
        if list["pending"] == 0 {
            break list;
        }
        assert!(Instant::now() < limit, "{list}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    assert_eq!(list["crawls"].as_array().unwrap().len(), 2);
    assert_eq!(
        list["unreadable"][0]["folder"],
        "example.com/2026-12-01 10.00.00"
    );
    app.get(&format!("/api/crawls/{id}/data")).await;
    assert!(broken.join("crawl.json").is_file());
    assert!(root.join("holidays/photos/1.jpg").is_file());
    // A settings file that is wrong is told, not ignored.
    let folder = Kept::new(&root).site_folder("https://example.com/");
    fs::write(folder.join("crawlroad.toml"), "[limits]\nnothing = 1\n").unwrap();
    let wrong = app.refused(
        Method::POST,
        "/api/check",
        json!({"address": "example.com"}),
    );
    assert_eq!(wrong.await, (422, "bad_config".into()));
    fs::write(folder.join("crawlroad.toml"), "[rules]\nnoindex = false\n").unwrap();
    let told = app
        .post("/api/check", json!({"address": "example.com"}))
        .await;
    assert_eq!(told["settings"]["disabled_rules"], json!(["noindex"]));
    app.close().await;
}

/// An old crawl, with a problem that this version does not know. It is told with
/// its code, and the rules that did not look are not said to have passed.
#[tokio::test]
async fn a_crawl_of_another_version_is_read() {
    let app = app("version").await;
    let mut crawl: Value = serde_json::from_str(include_str!("files/crawl-0.1.0.json")).unwrap();
    crawl["issues"][0]["code"] = json!("rule-of-tomorrow");
    let request = app.request(Method::POST, "/api/crawls");
    let request = request.header("content-type", "application/octet-stream");
    let (_, added) = read(request.body(crawl.to_string()).send().await.unwrap()).await;
    let id = added["crawl"].as_str().unwrap();
    for (lang, says) in [("en", "Another version"), ("es", "otra versión")] {
        let data = app.get(&format!("/api/crawls/{id}/data?lang={lang}")).await;
        assert_eq!(data["version"], crawl["version"]);
        let rules = data["rules"].as_array().unwrap();
        let strange = rules.iter().position(|rule| rule[0] == "rule-of-tomorrow");
        assert!(rules[strange.unwrap()][3].as_str().unwrap().contains(says));
        let issues = data["issues"].as_array().unwrap();
        assert!(issues.iter().any(|issue| issue[0] == strange.unwrap()));
        assert!(
            !rules
                .iter()
                .any(|rule| rule[0] == "hreflang-missing-return")
        );
        let link = app
            .link(json!({"crawl": id, "file": "report", "lang": lang}))
            .await;
        let page = app
            .open(link["url"].as_str().unwrap())
            .await
            .text()
            .await
            .unwrap();
        assert!(page.contains("rule-of-tomorrow"));
    }
    app.close().await;
}

/// The program as somebody runs it.
struct Program {
    child: Child,
    lines: Vec<String>,
}

impl Program {
    fn start(dir: &Path) -> Self {
        Self::of(
            Command::new(env!("CARGO_BIN_EXE_crawlroad"))
                .args(["ui", "--no-browser", "--folder"])
                .arg(dir.join("crawls"))
                .arg("--state")
                .arg(dir.join("state")),
        )
    }

    /// Whatever opens it.
    fn of(command: &mut Command) -> Self {
        let mut child = command.stdout(Stdio::piped()).spawn().unwrap();
        let mut lines = Vec::new();
        for line in BufReader::new(child.stdout.take().unwrap()).lines() {
            lines.push(line.unwrap());
            if lines.last().unwrap().contains("/#") {
                break;
            }
        }
        Self { child, lines }
    }

    /// The address and the ticket.
    fn page(&self) -> (String, String) {
        let last = self.lines.last().unwrap().trim();
        let (base, ticket) = last.split_once("/#").unwrap();
        (base.to_string(), ticket.to_string())
    }

    async fn ask(&self, key: &str, path: &str, body: Value) -> Value {
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        let request = http
            .post(format!("{}{path}", self.page().0))
            .bearer_auth(key);
        let request = request.header("content-type", "application/json");
        let (status, answer) = read(request.body(body.to_string()).send().await.unwrap()).await;
        assert_eq!(status, 200, "{answer}");
        answer
    }

    async fn enter(&self, ticket: &str) -> String {
        let key = self.ask("", "/api/enter", json!({"ticket": ticket})).await;
        key["key"].as_str().unwrap().to_string()
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[tokio::test]
async fn a_second_program_opens_another_page_of_the_first() {
    let dir = folder("second");
    let mut first = Program::start(&dir);
    let (base, ticket) = first.page();
    assert!(base.starts_with("http://127.0.0.1:"));
    first.enter(&ticket).await;
    let mut second = Program::start(&dir);
    assert!(second.child.wait().unwrap().success());
    assert!(
        second.lines[0].contains("already open"),
        "{:?}",
        second.lines
    );
    let (other_base, other) = second.page();
    assert_eq!(other_base, base);
    let key = first.enter(&other).await;

    // Another folder is another program.
    let elsewhere = folder("second-elsewhere");
    let third = Program::start(&elsewhere);
    assert_ne!(third.page().0, base);

    // What is left beside the lock is only good to ask for tickets.
    let notes = fs::read_dir(dir.join("state")).unwrap();
    let mut notes = notes.map(|note| note.unwrap().path());
    let note = notes.find(|note| note.extension().is_some_and(|e| e == "json"));
    let note: Value = serde_json::from_slice(&fs::read(note.unwrap()).unwrap()).unwrap();
    let helper = note["helper"].as_str().unwrap();
    first.ask(helper, "/api/ticket", json!({})).await;
    let http = reqwest::Client::builder().no_proxy().build().unwrap();
    let request = http.get(format!("{base}/api/crawls")).bearer_auth(helper);
    assert_eq!(request.send().await.unwrap().status(), 401);

    first.ask(&key, "/api/quit", json!({})).await;
    assert!(first.child.wait().unwrap().success());
}

#[tokio::test]
async fn a_program_that_is_killed_leaves_nothing_shut() {
    let site = slow().await;
    let dir = folder("killed");
    let mut first = Program::start(&dir);
    let key = first.enter(&first.page().1).await;
    first
        .ask(&key, "/api/job", json!({"address": site.url("/")}))
        .await;
    while site.hits("/page-1") == 0 {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    first.child.kill().unwrap();
    first.child.wait().unwrap();
    let left = dir.join("crawls/127.0.0.1/2026-12-27 10.00.00.part");
    fs::create_dir_all(&left).unwrap();
    fs::write(left.join("crawl.json.gz"), "half").unwrap();

    let second = Program::start(&dir);
    assert!(second.lines[0].contains("is open"), "{:?}", second.lines);
    assert!(!left.exists());
    // The key of the one that died opens nothing.
    let http = reqwest::Client::builder().no_proxy().build().unwrap();
    let request = http.get(format!("{}/api/crawls", second.page().0));
    assert_eq!(request.bearer_auth(key).send().await.unwrap().status(), 401);
    let key = second.enter(&second.page().1).await;
    second.ask(&key, "/api/quit", json!({})).await;
}

/// The window of a terminal, for the program to be in it. `script` is that: when
/// it is killed, the terminal goes away with the program inside.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn closing_the_window_keeps_the_crawl() {
    let site = slow().await;
    let dir = folder("window");
    let command = format!(
        "exec '{}' ui --no-browser --folder '{}' --state '{}'",
        env!("CARGO_BIN_EXE_crawlroad"),
        dir.join("crawls").display(),
        dir.join("state").display()
    );
    let mut window = Command::new("script");
    window.args(["--quiet", "--command", &command, "/dev/null"]);
    let mut first = Program::of(&mut window);
    let key = first.enter(&first.page().1).await;
    first
        .ask(&key, "/api/job", json!({"address": site.url("/")}))
        .await;
    while site.hits("/page-1") == 0 {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    first.child.kill().unwrap();
    first.child.wait().unwrap();

    // The program ends on its own, with the crawl in its folder.
    let of_the_site = dir.join("crawls/127.0.0.1");
    let kept = || {
        let folders = fs::read_dir(&of_the_site).into_iter().flatten().flatten();
        folders
            .map(|folder| folder.path().join("crawl.json.gz"))
            .any(|file| file.exists() && !file.to_string_lossy().contains(".part"))
    };
    for _ in 0..500 {
        if kept() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("the crawl was lost");
}

// ------------------------------------------------------------- the document

const DOCUMENT: &str = include_str!("../docs/API.md");

/// The names that the examples of the document use, for what is different each
/// time.
const EXAMPLE_SITE: &str = "https://example.com";
const EXAMPLE_JOB: &str = "k3JQv0xWb9aZ";
const EXAMPLE_FIRST: &str = "19d3c5e07ab2f864";
const EXAMPLE_LAST: &str = "7c0f2a9be41d5386";

/// The example that comes after `<!-- example: name -->`.
fn example(name: &str) -> Vec<Value> {
    let mark = format!("<!-- example: {name} -->");
    let (_, rest) = DOCUMENT
        .split_once(&mark)
        .unwrap_or_else(|| panic!("docs/API.md has no example of {name}"));
    let (_, rest) = rest.split_once("```").unwrap();
    let (kind, rest) = rest.split_once('\n').unwrap();
    let (text, _) = rest.split_once("```").unwrap();
    let read =
        |text| serde_json::from_str(text).unwrap_or_else(|error| panic!("{name}: {error}: {text}"));
    match kind.trim() {
        "json" => vec![read(text)],
        "ndjson" => text.lines().map(read).collect(),
        other => panic!("{name} is {other}"),
    }
}

/// Every value in it, with where it is and what it is. The items of a list are
/// one and the same thing.
fn shape(value: &Value, path: &str, found: &mut BTreeMap<String, BTreeSet<&'static str>>) {
    let kind = match value {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "list",
        Value::Object(_) => "object",
    };
    found.entry(path.to_string()).or_default().insert(kind);
    match value {
        Value::Array(items) => {
            let path = format!("{path}[]");
            items.iter().for_each(|item| shape(item, &path, found));
        }
        Value::Object(fields) => {
            for (name, value) in fields {
                let path = format!("{path}.{name}");
                shape(value, path.trim_start_matches('.'), found);
            }
        }
        _ => {}
    }
}

/// The example and the real one have the same fields, and of the same kind.
fn check_example(name: &str, real: &[Value]) {
    let shapes = |values: &[Value]| {
        let mut found = BTreeMap::new();
        for value in values {
            // The messages of the stream are each one of a type.
            let kind = value["type"].as_str().map(|kind| format!("{kind}:"));
            shape(value, &kind.unwrap_or_default(), &mut found);
        }
        found
    };
    let (told, real_shape) = (shapes(&example(name)), shapes(real));
    // What may be null can be it in one and not in the other. Then what it has
    // inside is only in one of them.
    let is_null = |path: &str| {
        let ancestors = path.match_indices(['.', '[']).map(|(at, _)| &path[..at]);
        ancestors.chain([path]).any(|path| {
            [&told, &real_shape]
                .iter()
                .any(|shapes| shapes.get(path).is_some_and(|kinds| kinds.contains("null")))
        })
    };
    let paths: BTreeSet<&String> = told.keys().chain(real_shape.keys()).collect();
    let mut wrong = String::new();
    for path in paths {
        let (told, real) = (told.get(path), real_shape.get(path));
        if told != real && !is_null(path) {
            wrong.push_str(&format!("  {path}: it says {told:?} and it is {real:?}\n"));
        }
    }
    assert!(wrong.is_empty(), "docs/API.md, example {name}:\n{wrong}");
}

/// The keys in the table that comes after `<!-- keys: name -->`.
fn keys_told(name: &str) -> BTreeSet<String> {
    let mark = format!("<!-- keys: {name} -->");
    let (_, rest) = DOCUMENT.split_once(&mark).expect("the table is there");
    let rows = rest
        .trim_start()
        .lines()
        .take_while(|line| line.starts_with('|'));
    let cells = rows.filter_map(|row| row.split('|').nth(1));
    let mut keys = BTreeSet::new();
    for cell in cells {
        // Several can go together: `a`, `b`
        keys.extend(cell.split('`').skip(1).step_by(2).map(String::from));
    }
    keys
}

/// Every key of the data is in its table, and nothing else, except for the
/// ones that this site does not have.
fn check_keys(name: &str, real: &[&Value], rare: &[&str]) {
    let mut found = BTreeMap::new();
    real.iter().for_each(|real| shape(real, "", &mut found));
    let real: BTreeSet<String> = found
        .into_keys()
        // These are told where they come first.
        .filter(|path| !path.starts_with("settings.") && !path.starts_with("summary."))
        // The words of the site in a detail.
        .filter(|path| !path.ends_with("[].q"))
        .map(|path| path.trim_end_matches("[]").to_string())
        .filter(|path| !path.is_empty())
        .collect();
    let told = keys_told(name).into_iter();
    let told: BTreeSet<_> = told
        .map(|key| key.trim_end_matches("[]").to_string())
        .collect();
    let untold: Vec<_> = real.difference(&told).collect();
    assert!(
        untold.is_empty(),
        "docs/API.md does not tell {untold:?} of {name}"
    );
    let unseen: Vec<_> = told
        .difference(&real)
        .filter(|k| !rare.contains(&k.as_str()))
        .collect();
    assert!(
        unseen.is_empty(),
        "docs/API.md tells {unseen:?} of {name}, and it is not there"
    );
}

/// Somebody has to be able to write the application with the document alone.
/// Its requests are sent as they are, and its answers are compared with the
/// real ones.
#[tokio::test]
async fn the_document_is_true() {
    let other = small().await;
    let site = serve(|addr| varied(addr, other.addr, false)).await;
    let app = app("document").await;
    let folder = Kept::new(app.dir.join("crawls")).site_folder(&site.url("/"));
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("crawlroad.toml"),
        "[rules]\nnoindex = false\n[extract]\nprice = { css = \".price\" }\n",
    )
    .unwrap();
    let mut names = vec![(EXAMPLE_SITE, site.url(""))];
    let asked = |name: &str, names: &[(&str, String)]| {
        let mut text = example(name).remove(0).to_string();
        for (told, real) in names {
            text = text.replace(told, real);
        }
        serde_json::from_str::<Value>(&text).unwrap()
    };
    let mut real: BTreeMap<&str, Vec<Value>> = BTreeMap::new();

    let ticket = app.post("/api/ticket", json!({})).await;
    let request = app.http.post(format!("{}/api/enter", app.base));
    let request = request
        .header("content-type", "application/json")
        .body(ticket.to_string());
    real.insert("enter", vec![read(request.send().await.unwrap()).await.1]);
    real.insert("enter.asked", vec![ticket.clone()]);
    real.insert("ticket", vec![ticket]);
    real.insert("about", vec![app.get("/api/about").await]);
    real.insert(
        "check",
        vec![app.post("/api/check", asked("check.asked", &names)).await],
    );

    // The first crawl, followed from the beginning.
    let started = app.post("/api/job", asked("job.asked", &names)).await;
    let job = started["job"].as_str().unwrap().to_string();
    let mut stream = app.stream(&job, 0).await;
    let mut messages = Vec::new();
    while messages
        .last()
        .is_none_or(|last: &Value| last["type"] != "ended")
    {
        messages.push(stream.next().await.unwrap());
    }
    real.insert("job", vec![started]);
    let first = messages.last().unwrap()["outcome"]["crawl"]
        .as_str()
        .unwrap()
        .to_string();
    messages.push(stream.until("crawls").await);
    messages.push(stream.until("beat").await);
    names.push((EXAMPLE_FIRST, first));

    // Another one that is worse, with notes, and something that is not a crawl.
    let broken = app.dir.join("crawls/example.com/2026-12-01 10.00.00");
    fs::create_dir_all(&broken).unwrap();
    fs::write(broken.join("crawl.json"), "{\"half").unwrap();
    tokio::time::sleep(Duration::from_millis(1100)).await;
    site.becomes(varied(site.addr, other.addr, true));
    let last = app.kept(asked("job.asked", &names)).await;
    names.push((EXAMPLE_LAST, last.clone()));
    let path = format!("/api/crawls/{last}");
    let (status, notes) = app
        .send(Method::PATCH, &path, asked("notes.asked", &names))
        .await;
    assert_eq!(status, 200, "{notes}");
    real.insert("notes", vec![notes]);
    let limit = Instant::now() + Duration::from_secs(20);
    let list = loop {
        let list = app.get("/api/crawls").await;
        if list["crawls"][0]["change"].is_object() && list["pending"] == 0 {
            break list;
        }
        assert!(Instant::now() < limit, "{list}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    real.insert("crawls", vec![list]);
    let link = app.link(asked("files.asked", &names)).await;
    assert_eq!(app.open(link["url"].as_str().unwrap()).await.status(), 200);
    real.insert("files", vec![link]);
    let data = app.get(&format!("{path}/data")).await;
    let changes = app.get(&format!("{path}/changes")).await;

    // Against one that was not made in the same way.
    tokio::time::sleep(Duration::from_millis(1100)).await;
    let cut = app
        .kept(json!({"address": site.url("/"), "max_urls": 4}))
        .await;
    let unlike = app.get(&format!("/api/crawls/{cut}/changes")).await;

    // The other ways to end, and to be told of an error.
    let slow = slow().await;
    let slow_job = app.start(json!({"address": slow.url("/")})).await;
    names.push((EXAMPLE_JOB, slow_job));
    let busy = app
        .send(Method::POST, "/api/job", asked("job.asked", &names))
        .await;
    real.insert("error.crawling", vec![busy.1]);
    let stopped = app.post("/api/job/stop", asked("stop.asked", &names)).await;
    real.insert("stop", vec![stopped]);
    messages.push(app.stream("", 0).await.until("ended").await);
    let shut = json!({"address": format!("http://{NOWHERE}/")});
    messages.push(json!({"type": "ended", "outcome": app.crawl(shut).await}));
    let wrong = app
        .send(Method::POST, "/api/check", asked("error.asked", &names))
        .await;
    assert_eq!(wrong.0, 422);
    real.insert("error", vec![wrong.1]);
    let deleted = app.send(Method::DELETE, &path, Value::Null).await;
    real.insert("deleted", vec![deleted.1]);
    let mut stream = app.stream("", 0).await;
    let quit = app.post("/api/quit", asked("quit.asked", &names)).await;
    real.insert("quit", vec![quit]);
    messages.push(stream.until("closing").await);
    messages.push(json!({"type": "again"}));
    real.insert("stream", messages);
    app.task.await.unwrap();

    // To write the examples from what it really says.
    let all = json!({"examples": real, "data": data, "changes": changes});
    let written = serde_json::to_string_pretty(&all).unwrap();
    fs::write(app.dir.join("real.json"), written).unwrap();

    for (name, real) in &real {
        check_example(name, real);
    }
    // What only comes with a list, with HTTPS or with a lot of something.
    let rare = [
        "list_file",
        "pages[].h.dl",
        "pages[].h.lu",
        "pages[].h.mx",
        "pages[].h.tl",
        "pages[].hbn",
        "pages[].hln",
        "pages[].lo.css",
    ];
    check_keys("data", &[&data], &rare);
    check_keys(
        "changes",
        &[&changes, &unlike],
        &["urls[].o", "was.cut", "was.limit"],
    );
}

/// The errors of the document are the ones that there are.
#[test]
fn the_document_has_every_error() {
    let (_, table) = DOCUMENT.split_once("<!-- errors -->").unwrap();
    let rows = table
        .trim_start()
        .lines()
        .take_while(|line| line.starts_with('|'));
    let told: Vec<String> = rows.skip(2).map(String::from).collect();
    let real = server::ERRORS
        .iter()
        .map(|(code, status, en, es)| format!("| `{code}` | {status} | {en} | {es} |"));
    let real: Vec<String> = real.collect();
    assert_eq!(told, real, "the table has to be:\n{}", real.join("\n"));
}

/// Ctrl+C: the crawl is stopped and kept.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn a_signal_keeps_the_crawl() {
    let site = slow().await;
    for signal in ["-INT", "-TERM"] {
        let dir = folder(&format!("signal{signal}"));
        let mut program = Program::start(&dir);
        let key = program.enter(&program.page().1).await;
        let asked = json!({"address": site.url("/"), "at_once": 2});
        program.ask(&key, "/api/job", asked).await;
        let before = site.requests().len();
        while site.requests().len() < before + 8 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let id = program.child.id().to_string();
        assert!(
            Command::new("kill")
                .args([signal, &id])
                .status()
                .unwrap()
                .success()
        );
        assert!(program.child.wait().unwrap().success());
        let kept = Kept::new(dir.join("crawls")).list().unwrap();
        assert!(kept.crawls[0].brief.interrupted, "{signal}");
    }
}
