//! `crawlroad.toml`, run as a user would: where it is found, what it changes,
//! what goes on top of it and what it leaves written in the results.

mod common;

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use common::{Reply, Site, html, serve};
use crawlroad::checks::RULES;
use serde_json::{Value, json};

/// A folder of its own for each test, to run the program in.
fn folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("config-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Run the program in `dir`. The site is served by this same process, so it
/// must not wait here.
async fn run(dir: &PathBuf, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_crawlroad"));
    command.args(args).current_dir(dir);
    tokio::task::spawn_blocking(move || command.output().expect("the program runs"))
        .await
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Crawl `url` into the folder `out` and give back `crawl.json` and the data
/// of the report.
async fn crawl(dir: &PathBuf, url: &str, args: &[&str]) -> (Output, Value, Value) {
    let output = run(dir, &[&[url, "--output", "out"], args].concat()).await;
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    let json = fs::read_to_string(dir.join("out/crawl.json")).unwrap();
    let report = fs::read_to_string(dir.join("out/report.html")).unwrap();
    let data = report
        .split_once(r#"id="report-data">"#)
        .and_then(|(_, rest)| rest.split_once("</script"))
        .expect("the data block")
        .0;
    (
        output,
        serde_json::from_str(&json).unwrap(),
        serde_json::from_str(data).unwrap(),
    )
}

/// The codes found on `url`, in order.
fn codes<'a>(json: &'a Value, url: &str) -> Vec<&'a str> {
    json["issues"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|issue| issue["url"] == url)
        .map(|issue| issue["code"].as_str().unwrap())
        .collect()
}

fn crawled(json: &Value, url: &str) -> bool {
    let pages = json["crawl"]["pages"].as_array().unwrap();
    pages.iter().any(|page| page["url"] == url)
}

/// A home page with a title of 63 characters, no `<h1>` and enough text, and two more
/// pages.
async fn site() -> Site {
    serve(|addr| {
        HashMap::from([
            (
                "/",
                Reply::Body(
                    "text/html",
                    format!(
                        r#"<html lang="en"><head><title>{}</title>
                        <meta name="description" content="{}">
                        <meta name="viewport" content="width=device-width">
                        <link rel="canonical" href="http://{addr}/"></head>
                        <body><a href="/tag/a">A</a> <a href="/post/b">B</a> {}</body></html>"#,
                        "t".repeat(63),
                        "d".repeat(100),
                        "word ".repeat(60)
                    ),
                ),
            ),
            ("/tag/a", html("A page of the tag called A", "", "")),
            ("/post/b", html("The post of the site called B", "", "")),
        ])
    })
    .await
}

const FILE: &str = "\
exclude = ['/tag/']

[limits]
title_max = 65

[rules]
missing-h1 = false
no-sitemap = false
";

#[tokio::test]
async fn without_a_file_nothing_is_said_about_it() {
    let (site, dir) = (site().await, folder("none"));
    let url = site.url("/");
    let (output, json, data) = crawl(&dir, &url, &[]).await;
    assert_eq!(
        codes(&json, &url),
        ["missing-h1", "title-too-long", "no-sitemap"]
    );
    assert_eq!(json["crawl"].get("config"), None);
    assert_eq!(data.get("config"), None);
    for key in ["config_file", "limits", "disabled_rules"] {
        assert_eq!(json["crawl"]["settings"].get(key), None, "{key}");
    }
    assert_eq!(data["rules"].as_array().unwrap().len(), RULES.len());
    assert!(!stdout(&output).contains("Settings file"));
}

#[tokio::test]
async fn the_file_of_the_current_folder_is_used_and_told() {
    let (site, dir) = (site().await, folder("found"));
    let url = site.url("/");
    fs::write(dir.join("crawlroad.toml"), FILE).unwrap();
    let (output, json, data) = crawl(&dir, &url, &[]).await;

    assert!(codes(&json, &url).is_empty(), "{}", json["issues"]);
    assert!(!crawled(&json, &site.url("/tag/a")));
    assert!(crawled(&json, &site.url("/post/b")));
    assert_eq!(site.hits("/tag/a"), 0);

    // In crawl.json: the settings, the command and what it needs.
    let crawl_json = &json["crawl"];
    let settings = &crawl_json["settings"];
    assert_eq!(settings["config_file"], true);
    assert_eq!(settings["exclude"], json!(["/tag/"]));
    assert_eq!(settings["limits"], json!({"title_max": 65}));
    assert_eq!(
        settings["disabled_rules"],
        json!(["missing-h1", "no-sitemap"])
    );
    assert_eq!(
        crawl_json["command"],
        format!("crawlroad {url} --exclude /tag/ --config crawlroad.toml --output report")
    );
    let config = "[limits]\ntitle_max = 65\n\n[rules]\nmissing-h1 = false\nno-sitemap = false\n";
    assert_eq!(crawl_json["config"], config);

    // In the report: the same, only the rules that ran and the new limit in
    // the texts.
    assert_eq!(data["settings"], *settings);
    assert_eq!(data["command"], crawl_json["command"]);
    assert_eq!(data["config"], json!(["crawlroad.toml", config]));
    assert_eq!(data["limits"]["title"], json!([20, 65]));
    let rules = data["rules"].as_array().unwrap();
    assert_eq!(rules.len(), RULES.len() - 2);
    assert!(rules.iter().all(|rule| rule[0] != "missing-h1"));
    let long = rules.iter().find(|r| r[0] == "title-too-long").unwrap();
    assert_eq!(long[2], "Title longer than 65 characters");

    let said = "Settings file       1 limit changed, 2 rules turned off, 1 URL pattern excluded";
    assert!(stdout(&output).contains(said), "{}", stdout(&output));

    // What was saved repeats the crawl, on any computer.
    let again = folder("again");
    fs::write(again.join("crawlroad.toml"), config).unwrap();
    let args = ["--exclude", "/tag/", "--config", "crawlroad.toml"];
    let (_, repeated, _) = crawl(&again, &url, &args).await;
    assert_eq!(repeated["issues"], json["issues"]);
    assert_eq!(repeated["crawl"]["settings"], *settings);
}

/// Findings are looked up by position in a list without the rules that are
/// off: each one has to keep its own.
#[tokio::test]
async fn findings_keep_their_rule_when_others_are_off() {
    let (site, dir) = (site().await, folder("positions"));
    fs::write(
        dir.join("crawlroad.toml"),
        "[rules]\nbroken-page = false\nmissing-h1 = false",
    )
    .unwrap();
    let (_, json, data) = crawl(&dir, &site.url("/"), &[]).await;
    let found = data["issues"].as_array().unwrap();
    let issues = json["issues"].as_array().unwrap();
    assert!(!issues.is_empty());
    assert_eq!(found.len(), issues.len());
    for (row, issue) in found.iter().zip(issues) {
        let rule = row[0].as_u64().unwrap() as usize;
        assert_eq!(data["rules"][rule][0], issue["code"]);
    }
}

#[tokio::test]
async fn the_command_line_goes_first() {
    let (site, dir) = (site().await, folder("precedence"));
    let url = site.url("/");
    fs::write(dir.join("crawlroad.toml"), FILE).unwrap();

    // --exclude takes the place of the exclusions of the file, and only that.
    let (_, json, _) = crawl(&dir, &url, &["--exclude", "/post/"]).await;
    assert!(crawled(&json, &site.url("/tag/a")));
    assert!(!crawled(&json, &site.url("/post/b")));
    let settings = &json["crawl"]["settings"];
    assert_eq!(settings["exclude"], json!(["/post/"]));
    assert_eq!(settings["limits"], json!({"title_max": 65}));

    // --config takes the place of the file of the folder, whole. Its name and
    // its folder are not written anywhere.
    fs::create_dir(dir.join("secret-client")).unwrap();
    fs::write(
        dir.join("secret-client/other.toml"),
        "[limits]\ntitle_max = 50",
    )
    .unwrap();
    let (_, json, data) = crawl(&dir, &url, &["--config", "secret-client/other.toml"]).await;
    assert!(crawled(&json, &site.url("/tag/a")));
    assert_eq!(
        codes(&json, &url),
        ["missing-h1", "title-too-long", "no-sitemap"]
    );
    for text in [json.to_string(), data.to_string()] {
        assert!(!text.contains("secret-client") && !text.contains("other.toml"));
        assert!(text.contains("--config crawlroad.toml"));
    }
}

/// The report is handed to other people.
#[tokio::test]
async fn passwords_in_the_file_are_not_saved() {
    let (site, dir) = (site().await, folder("password"));
    fs::write(
        dir.join("crawlroad.toml"),
        "exclude = ['http://ana:s3cret@example.com/x']",
    )
    .unwrap();
    crawl(&dir, &site.url("/"), &[]).await;
    for file in ["crawl.json", "report.html"] {
        let text = fs::read_to_string(dir.join("out").join(file)).unwrap();
        assert!(!text.contains("s3cret"), "{file}");
        assert!(text.contains("http://example.com/x"), "{file}");
    }
}

#[tokio::test]
async fn it_is_told_in_spanish_and_rules_that_are_off_do_not_fail_a_job() {
    let (site, dir) = (site().await, folder("spanish"));
    let url = site.url("/");
    let args = [url.as_str(), "--lang", "es", "--fail-on", "warning"];
    assert_eq!(run(&dir, &args).await.status.code(), Some(1));

    fs::write(
        dir.join("crawlroad.toml"),
        "[limits]\nslow_ms = 1500\ntitle_max = 61\n[rules]\nmissing-h1 = false\nmissing-canonical = false",
    )
    .unwrap();
    let output = run(&dir, &args).await;
    assert_eq!(output.status.code(), Some(0));
    let text = stdout(&output);
    assert!(
        text.contains("Archivo de ajustes  2 límites cambiados, 2 reglas desactivadas"),
        "{text}"
    );
    assert!(text.contains("Title de más de 61 caracteres"), "{text}");
}

/// Exit code 2, a message in English that says where, and nothing crawled.
#[tokio::test]
async fn mistakes_stop_the_program() {
    let (site, dir) = (site().await, folder("mistakes"));
    let url = site.url("/");
    for (text, message) in [
        ("limit = 3", "unknown field `limit`"),
        (
            "[limits]\ntitle_maxx = 65",
            "crawlroad.toml: there is no limit called 'title_maxx'. Did you mean 'title_max' or 'title_min'?",
        ),
        (
            "[limits]\ntitle_max = 'long'",
            "the limit 'title_max' has to be a whole number",
        ),
        (
            "[rules]\nno-title = false",
            "there is no rule called 'no-title'",
        ),
        ("exclude = ['[']", "is not a valid regex"),
    ] {
        fs::write(dir.join("crawlroad.toml"), text).unwrap();
        let output = run(&dir, &[&url, "--lang", "es"]).await;
        assert_eq!(output.status.code(), Some(2), "{text}");
        assert!(output.stdout.is_empty());
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains(message), "'{message}' not in: {error}");
    }

    // A file that was asked for has to be there.
    let output = run(&dir, &[&url, "--config", "none.toml"]).await;
    assert_eq!(output.status.code(), Some(2));
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("could not read none.toml"), "{error}");

    assert_eq!(site.hits("/"), 0);
}
