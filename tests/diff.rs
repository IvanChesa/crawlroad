//! Two crawls compared, end to end: `crawlroad diff` and `--baseline`.

mod common;

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::{Reply, Site, html, serve};
use serde_json::Value;

/// An empty folder for one test, inside `target`.
fn folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("diff-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

struct Ran {
    code: i32,
    out: String,
    err: String,
}

/// Run the program as a user would.
async fn run(args: &[&str]) -> Ran {
    let mut command = Command::new(env!("CARGO_BIN_EXE_crawlroad"));
    command.args(args);
    // The site is served by this same process: it must not wait here.
    let output = tokio::task::spawn_blocking(move || command.output().expect("the program runs"))
        .await
        .unwrap();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).replace("\r\n", "\n");
    Ran {
        code: output.status.code().unwrap(),
        out: text(&output.stdout),
        err: text(&output.stderr),
    }
}

/// The files of a folder, by name.
fn files(dir: &Path) -> BTreeMap<String, String> {
    let files = fs::read_dir(dir).unwrap().map(|file| file.unwrap());
    files
        .map(|file| {
            let name = file.file_name().into_string().unwrap();
            (name, fs::read_to_string(file.path()).unwrap())
        })
        .collect()
}

fn names(files: &BTreeMap<String, String>) -> Vec<&str> {
    files.keys().map(String::as_str).collect()
}

/// The data of a change report, as a browser would find it.
fn data(page: &str) -> Value {
    const START: &str = r#"<script type="application/json" id="report-data">"#;
    let start = page.find(START).expect("the data block") + START.len();
    let end = start + page[start..].find("</script").unwrap();
    assert!(!page[start..end].contains(['<', '>', '&', '\u{2028}', '\u{2029}']));
    serde_json::from_str(&page[start..end]).expect("the data block is JSON")
}

/// `change url field` of each row of `changes.csv`, with the code of the
/// problem as the field.
fn changes(table: &str) -> Vec<String> {
    let mut table = csv::Reader::from_reader(table.as_bytes());
    let rows = table.records().map(|row| row.unwrap());
    rows.map(|row| format!("{} {} {}{}", &row[0], &row[1], &row[2], &row[6]))
        .collect()
}

const MENU: &str = r#"<a href="/">Home</a> <a href="/a">A</a> <a href="/b">B</a>
    <a href="/c">C</a> <a href="/d">D</a>"#;

fn page(title: &str) -> Reply {
    let words: String = (0..220)
        .map(|i| format!("{title}{} ", i * 7919 % 193))
        .collect();
    html(
        &format!("The page called {title} of the site"),
        "",
        &format!("{MENU}<p>{words}</p>"),
    )
}

fn before() -> HashMap<&'static str, Reply> {
    HashMap::from([
        ("/", page("home")),
        ("/a", page("a")),
        ("/b", page("b")),
        ("/c", page("c")),
    ])
}

/// `/b` is an error, `/d`, that was one, is not, and `/c` has another title.
fn after() -> HashMap<&'static str, Reply> {
    HashMap::from([
        ("/", page("home")),
        ("/a", page("a")),
        ("/c", page("other")),
        ("/d", page("d")),
    ])
}

/// The site, and the folder of a crawl of each of its two versions.
async fn two_crawls(name: &str) -> (Site, String, String) {
    let dir = folder(name);
    let [was, now] = ["was", "now"].map(|side| dir.join(side).to_str().unwrap().to_string());
    let site = serve(|_| before()).await;
    assert_eq!(run(&[&site.url("/"), "--output", &was]).await.code, 0);
    site.becomes(after());
    assert_eq!(run(&[&site.url("/"), "--output", &now]).await.code, 0);
    (site, was, now)
}

#[tokio::test]
async fn two_folders_are_compared() {
    let (site, was, now) = two_crawls("two").await;
    let dir = folder("two-changes");
    let output = dir.to_str().unwrap();

    let ran = run(&["diff", &was, &now, "--output", output]).await;
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert!(ran.out.contains("Worse in some things"), "{}", ran.out);
    assert!(ran.out.contains("4 → 4"), "{}", ran.out);
    let written = files(&dir);
    assert_eq!(names(&written), ["changes.csv", "changes.html"]);

    let header = written["changes.csv"].lines().next().unwrap();
    assert_eq!(
        header,
        "change,url,field,previous,current,severity,code,detail,not_compared_because"
    );
    let rows = changes(&written["changes.csv"]);
    for row in [
        format!("url_changed {} status", site.url("/b")),
        format!("url_changed {} indexable", site.url("/d")),
        format!("url_changed {} title", site.url("/c")),
        format!("problem_new {} broken-page", site.url("/b")),
        format!("problem_solved {} broken-page", site.url("/d")),
    ] {
        assert!(rows.contains(&row), "{row} is not in {rows:#?}");
    }

    let data = data(&written["changes.html"]);
    assert_eq!(data["verdict"], "mixed");
    assert_eq!(data["counts"]["start"], 4);
    assert_eq!(data["counts"]["end"], 4);
    let steps = data["steps"].as_array().unwrap();
    let steps: Vec<_> = steps
        .iter()
        .map(|step| step["k"].as_str().unwrap())
        .collect();
    assert_eq!(steps, ["broken", "back"]);
    assert_eq!(data["changed"].as_array().unwrap().len(), 1);

    // A file is the same as the folder it is in, and nothing else is written.
    let file = Path::new(&was).join("crawl.json");
    let again = run(&["diff", file.to_str().unwrap(), &now]).await;
    assert_eq!(again.code, 0);
    let verdict = |out: &str| out.lines().take(20).collect::<Vec<_>>().join("\n");
    assert_eq!(verdict(&again.out), verdict(&ran.out));
    assert!(again.out.contains("--output"), "{}", again.out);
}

/// The same crawls give the same files, but for the nonce, and the language
/// changes the page and not the table.
#[tokio::test]
async fn the_table_does_not_depend_on_the_language() {
    let (_site, was, now) = two_crawls("lang").await;
    let mut written = Vec::new();
    for (name, lang) in [("en", "en"), ("en-2", "en"), ("es", "es")] {
        let dir = folder(&format!("lang-{name}"));
        let output = dir.to_str().unwrap();
        let ran = run(&["diff", &was, &now, "--output", output, "--lang", lang]).await;
        assert_eq!(ran.code, 0, "{}", ran.err);
        written.push((ran.out, files(&dir)));
    }
    let [(_, one), (_, two), (out, es)] = &written[..] else {
        unreachable!()
    };
    assert_eq!(data(&one["changes.html"]), data(&two["changes.html"]));
    assert_eq!(one["changes.csv"], two["changes.csv"]);
    assert_eq!(one["changes.csv"], es["changes.csv"]);
    assert!(out.contains("Peor en unas cosas"), "{out}");
    assert!(es["changes.html"].contains(r#"<html lang="es""#));
}

#[tokio::test]
async fn nothing_has_changed() {
    let (site, _, now) = two_crawls("still").await;
    let again = folder("still-again");
    let again = again.to_str().unwrap();
    assert_eq!(run(&[&site.url("/"), "--output", again]).await.code, 0);
    let ran = run(&["diff", &now, again, "--fail-on", "notice"]).await;
    assert_eq!(ran.code, 0, "{}", ran.out);
    assert!(ran.out.contains("Nothing has changed."), "{}", ran.out);
}

#[tokio::test]
async fn new_problems_can_fail() {
    let (_site, was, now) = two_crawls("fail").await;
    assert_eq!(
        run(&["diff", &was, &now, "--fail-on", "error"]).await.code,
        1
    );
    // Whatever was there is not new, and it was the first one that had it.
    assert_eq!(
        run(&["diff", &now, &now, "--fail-on", "notice"]).await.code,
        0
    );
}

#[tokio::test]
async fn what_cannot_be_compared_is_refused() {
    let (_site, was, _) = two_crawls("refused").await;
    let dir = folder("refused-none");
    let output = dir.to_str().unwrap();
    let old = "tests/files/crawl-0.1.0.json";
    let ran = run(&["diff", old, &was, "--output", output]).await;
    assert_eq!(ran.code, 2);
    assert!(ran.err.contains("different sites"), "{}", ran.err);
    let ran = run(&["diff", output, &was, "--output", output]).await;
    assert_eq!(ran.code, 2);
    assert!(ran.err.contains("crawl.json"), "{}", ran.err);
    assert!(files(&dir).is_empty());

    // A file of 0.1.0 can be compared.
    let ran = run(&["diff", old, old, "--output", output]).await;
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert!(ran.out.contains("Nothing has changed."), "{}", ran.out);
}

/// The crawl of every day, in the same folder: each one is compared with the
/// one before, that it replaces.
#[tokio::test]
async fn a_baseline_in_the_folder_of_the_output() {
    let site = serve(|_| before()).await;
    let dir = folder("baseline");
    let output = dir.to_str().unwrap();
    let url = site.url("/");
    let every_day = [&*url, "--output", output, "--baseline", output];

    // The first day there is nothing to compare with: it is said before
    // asking the site for anything.
    let ran = run(&every_day).await;
    assert_eq!(ran.code, 2);
    assert!(ran.err.contains("crawl.json"), "{}", ran.err);
    assert_eq!(site.hits("/"), 0);
    assert!(files(&dir).is_empty());

    assert_eq!(run(&[&url, "--output", output]).await.code, 0);
    let first = files(&dir);
    assert!(!first.contains_key("changes.html"));

    site.becomes(after());
    let failing = [&every_day[..], &["--fail-on", "error"]].concat();
    let ran = run(&failing).await;
    assert_eq!(ran.code, 1, "{}", ran.err);
    assert!(ran.out.contains("Worse in some things"), "{}", ran.out);
    let second = files(&dir);
    assert_ne!(first["crawl.json"], second["crawl.json"]);
    assert_eq!(data(&second["changes.html"])["verdict"], "mixed");
    assert!(
        changes(&second["changes.csv"])
            .contains(&format!("problem_new {} broken-page", site.url("/b")))
    );

    // The third is compared with the second: that error is not new any more,
    // although it is still an error.
    let ran = run(&failing).await;
    assert_eq!(ran.code, 0, "{}", ran.out);
    assert!(ran.out.contains("Nothing has changed."), "{}", ran.out);
    let alone = run(&[&url, "--fail-on", "error"]).await;
    assert_eq!(alone.code, 1);
}

#[tokio::test]
async fn a_baseline_of_another_site_is_refused_before_the_crawl() {
    let site = serve(|_| before()).await;
    let dir = folder("baseline-other");
    let output = dir.to_str().unwrap();
    let old = "tests/files/crawl-0.1.0.json";
    let ran = run(&[&site.url("/"), "--output", output, "--baseline", old]).await;
    assert_eq!(ran.code, 2);
    assert!(ran.err.contains("different sites"), "{}", ran.err);
    assert_eq!(site.hits("/"), 0);
    assert!(files(&dir).is_empty());
}

/// What the second crawl did not reach is told, and does not fail.
#[tokio::test]
async fn a_cut_crawl_is_not_worse() {
    let (site, was, now) = two_crawls("cut").await;
    let dir = folder("cut-changes");
    let output = dir.to_str().unwrap();
    for baseline in [&was, &now] {
        site.becomes(if baseline == &was { before() } else { after() });
        let args = [&*site.url("/"), "--max-pages", "2", "--baseline", baseline];
        let more = ["--output", output, "--fail-on", "notice"];
        let ran = run(&[&args[..], &more].concat()).await;
        assert_eq!(ran.code, 0, "{}", ran.out);
        assert!(
            ran.out.contains("stopped at its limit of 2 URLs"),
            "{}",
            ran.out
        );
        let written = files(&dir);
        let rows = changes(&written["changes.csv"]);
        assert!(
            !rows.iter().any(|row| row.starts_with("url_gone")),
            "{rows:#?}"
        );
        assert!(rows.iter().any(|row| row.starts_with("url_not_compared")));
        assert_eq!(data(&written["changes.html"])["verdict"], "same");
    }
}

/// A crawl that is stopped does not replace the one it is compared with.
#[cfg(unix)]
#[tokio::test]
async fn a_stopped_crawl_leaves_its_baseline() {
    let site = serve(|_| before()).await;
    let dir = folder("stopped");
    let output = dir.to_str().unwrap().to_string();
    assert_eq!(run(&[&site.url("/"), "--output", &output]).await.code, 0);
    let first = files(&dir);

    let elsewhere = folder("stopped-elsewhere");
    for (to, kept) in [(&dir, true), (&elsewhere, false)] {
        let hits = site.hits("/a");
        let child = Command::new(env!("CARGO_BIN_EXE_crawlroad"))
            .args([&site.url("/"), "--baseline", &output, "--output"])
            .arg(to)
            .args(["--delay", "2000", "--concurrency", "1"])
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        while site.hits("/a") == hits {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        let id = child.id().to_string();
        assert!(
            Command::new("kill")
                .args(["-INT", &id])
                .status()
                .unwrap()
                .success()
        );
        let ended = tokio::task::spawn_blocking(move || child.wait_with_output().unwrap());
        let ended = ended.await.unwrap();
        let out = String::from_utf8_lossy(&ended.stdout);
        assert_eq!(ended.status.code(), Some(0), "{out}");
        assert!(out.contains("was interrupted"), "{out}");
        assert_eq!(out.contains("nothing was written"), kept, "{out}");
    }
    assert_eq!(files(&dir), first);
    assert!(files(&elsewhere).contains_key("changes.html"));
}

/// The two crawls the other way round: they are compared so, and it says it.
#[tokio::test]
async fn the_wrong_order_is_told() {
    let (_site, was, now) = two_crawls("order").await;
    let dir = folder("order-changes");
    let output = dir.to_str().unwrap();
    // They can be of the same second, so one of them is moved, to a time that
    // is earlier although its text is not.
    let file = Path::new(&was).join("crawl.json");
    let mut json: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    json["crawl"]["started"] = "2020-01-01T10:00:00+05:00".into();
    fs::write(&file, json.to_string()).unwrap();

    for (lang, told, heading) in [
        (
            "en",
            "The first crawl is the later one.",
            "Look at the order",
        ),
        (
            "es",
            "El primer rastreo es el más reciente.",
            "Mira el orden",
        ),
    ] {
        let end = ["--output", output, "--lang", lang];
        let ran = run(&[&["diff", &now, &was][..], &end].concat()).await;
        assert_eq!(ran.code, 0, "{}", ran.err);
        assert!(ran.out.contains(told), "{}", ran.out);
        assert!(ran.out.contains(heading), "{}", ran.out);
        let page = data(&files(&dir)["changes.html"]);
        assert_eq!(page["differs"][0]["k"], "order");
        assert_eq!(page["differs"][0]["what"], told);
        // As they were given: what is an error in the later one is solved.
        assert_eq!(page["now"]["started"], "2020-01-01T10:00:00+05:00");

        let ran = run(&[&["diff", &was, &now][..], &end].concat()).await;
        assert!(!ran.out.contains(told), "{}", ran.out);
        let page = data(&files(&dir)["changes.html"]);
        assert_eq!(page["differs"].as_array().unwrap().len(), 0);
    }
}

/// A `crawl.json` that nobody crawled: its names are refused, and the rest of
/// what it says of itself is text.
#[tokio::test]
async fn a_hostile_file_cannot_get_out_of_the_data() {
    const BAD: &str = "x\"><h1 id=INJECTED>hacked</h1><img src=x onerror=alert(1)></script>";
    let (_site, was, now) = two_crawls("file").await;
    let dir = folder("file-changes");
    let output = dir.to_str().unwrap();
    let file = Path::new(&now).join("crawl.json");
    let good: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();

    let mut json = good.clone();
    json["rules"]["run"][BAD] = 1.into();
    json["issues"][0]["code"] = BAD.into();
    fs::write(&file, json.to_string()).unwrap();
    for args in [["diff", &was, &now], ["diff", &now, &was]] {
        let ran = run(&[&args[..], &["--output", output]].concat()).await;
        assert_eq!(ran.code, 2, "{}", ran.out);
        assert!(ran.err.contains("is not the code of a rule"), "{}", ran.err);
    }
    assert!(files(&dir).is_empty());

    let mut json = good;
    json["version"] = BAD.into();
    json["crawl"]["started"] = BAD.into();
    json["crawl"]["command"] = BAD.into();
    json["crawl"]["settings"]["user_agent"] = BAD.into();
    json["crawl"]["settings"]["exclude"] = vec![BAD].into();
    for page in json["crawl"]["pages"].as_array_mut().unwrap() {
        page["error"] = BAD.into();
        if page["html"].is_object() {
            page["html"]["lang"] = BAD.into();
        }
    }
    json["issues"][0]["detail"] = BAD.into();
    json["issues"][0]["data"] = serde_json::json!({ "kind": BAD });
    fs::write(&file, json.to_string()).unwrap();
    let ran = run(&["diff", &was, &now, "--output", output]).await;
    assert_eq!(ran.code, 0, "{}", ran.err);
    let page = &files(&dir)["changes.html"];
    assert_eq!(page.matches("<script").count(), 4);
    assert_eq!(page.matches("</script").count(), 4);
    assert!(!page.contains("<h1 id=INJECTED"));
    assert_eq!(data(page)["now"]["version"], BAD);
}

/// Text that tries to break the page, in either crawl.
#[tokio::test]
async fn a_hostile_page_cannot_get_out_of_the_data() {
    const TITLE: &str = "&lt;/script&gt;&lt;img src=x onerror=alert(1)&gt;&lt;!-- {{data}}";
    let hostile = || {
        let link = r#"<a href="/x?q=</script><img src=x onerror=alert(2)>">x</a>"#;
        let head = r#"<link rel="canonical" href="/c?</script><script>alert(3)">"#;
        HashMap::from([
            ("/", html(TITLE, "", &format!("{MENU}{link}"))),
            ("/a", html(TITLE, head, MENU)),
        ])
    };
    let site = serve(|_| hostile()).await;
    let dir = folder("hostile");
    let [bad, good] = ["bad", "good"].map(|side| dir.join(side).to_str().unwrap().to_string());
    assert_eq!(run(&[&site.url("/"), "--output", &bad]).await.code, 0);
    site.becomes(before());
    assert_eq!(run(&[&site.url("/"), "--output", &good]).await.code, 0);
    for (name, was, now) in [("before", &bad, &good), ("after", &good, &bad)] {
        let output = dir.join(name);
        let ran = run(&["diff", was, now, "--output", output.to_str().unwrap()]).await;
        assert_eq!(ran.code, 0, "{}", ran.err);
        let page = &files(&output)["changes.html"];
        assert_eq!(page.matches("<script").count(), 4);
        assert_eq!(page.matches("</script").count(), 4);
        assert!(!page.contains("<img"));
        let text = data(page).to_string();
        assert!(
            text.contains("</script><img src=x onerror=alert(1)><!-- {{data}}"),
            "{text}"
        );
    }
}
