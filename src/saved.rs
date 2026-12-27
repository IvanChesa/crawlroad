//! `crawl.json`: a crawl on disk, which this version or a later one can read
//! again to compare it with another.
//!
//! The format has a number, [`FORMAT`]. It goes up when a program that knows
//! the one before would take something in the new file for what it is not: a
//! field that goes away, that changes its name or its meaning, or that is
//! needed to understand the others. A new field that can be ignored does not
//! make it go up. The README says it to whoever reads these files.
//!
//! A program reads its own format and all the ones before, and refuses the ones
//! after. What it reads can come from anywhere, so nothing in a file can make it
//! panic, and what is missing is an error: a status that is not there is not the
//! same as a page that did not answer.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use flate2::Compression;
use flate2::read::MultiGzDecoder;
use flate2::write::GzEncoder;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::error::Category;
use url::Url;

use crate::checks::redirects::{Finding, loop_of};
use crate::checks::{Issue, RULES, limits, rules_of_0_1, work_done};
use crate::detail::Detail;
use crate::model::CrawlResult;
use crate::report::Summary;
use crate::{BRAND, NAME};

/// The format that this version writes. Version 0.1.0 did not number it: it
/// is read as 0.
pub const FORMAT: u32 = 1;

/// The name of the file in the folder of `--output`.
pub const FILE: &str = "crawl.json";

/// The same, compressed with gzip: how the crawls that are kept take less than
/// a tenth of the disk. See [`crate::kept`].
pub const PACKED_FILE: &str = "crawl.json.gz";

/// With 10,000 pages of 100 links it takes a second and leaves 8 MB of 315. The
/// next levels take longer and leave almost the same.
pub(crate) const COMPRESSION: Compression = Compression::new(3);

/// What a crawl can take in memory as text. A few megabytes of gzip can be made
/// to grow without end, and the file can come from anyone.
const SIZE_MAX: u64 = 4 << 30;

/// A crawl and what was found in it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Saved<'a> {
    pub tool: Cow<'a, str>,
    /// The version that wrote it.
    pub version: Cow<'a, str>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub format: u32,
    pub summary: Summary,
    #[serde(default)]
    pub rules: RulesUsed,
    pub issues: Cow<'a, [Issue]>,
    /// The texts and the structured data that the rules looked at are not in
    /// the file. A crawl that was read cannot be judged again.
    pub crawl: Cow<'a, CrawlResult>,
}

/// What the pages were judged with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RulesUsed {
    /// The rules that did their work, by code, each with its revision: the
    /// number goes up when a rule starts to find other things on the same site.
    pub run: BTreeMap<Cow<'static, str>, u32>,
    /// The ones that this version had and that did not: they were turned off,
    /// the way of crawling left out what they need, or the crawl was cut before
    /// getting to it. That they found nothing says nothing.
    pub not_run: Vec<Cow<'static, str>>,
    /// Every limit with the value it had, changed or not.
    pub limits: BTreeMap<Cow<'static, str>, u64>,
}

impl RulesUsed {
    fn of(crawl: &CrawlResult) -> Self {
        let (run, not_run) = work_done(crawl, RULES.iter());
        let used = &crawl.settings.limits;
        Self {
            run: run.into_iter().map(|(code, n)| (code.into(), n)).collect(),
            not_run: not_run.into_iter().map(Cow::from).collect(),
            limits: limits()
                .map(|limit| (limit.name.into(), used.get(limit)))
                .collect(),
        }
    }

    /// Version 0.1.0 had 38 rules, all in their first revision, and these
    /// limits, which could not be changed.
    fn of_version_0_1(crawl: &CrawlResult) -> Self {
        let (run, not_run) = work_done(crawl, rules_of_0_1());
        let limits = [
            ("title_min", 20),
            ("title_max", 60),
            ("description_min", 70),
            ("description_max", 160),
            ("slow_ms", 2000),
            ("deep_clicks", 4),
        ];
        Self {
            run: run.into_iter().map(|(code, _)| (code.into(), 1)).collect(),
            not_run: not_run.into_iter().map(Cow::from).collect(),
            limits: limits.map(|(name, value)| (name.into(), value)).into(),
        }
    }
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

/// For a field that can be `null` but has to be there.
pub(crate) fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<T, D::Error> {
    T::deserialize(d)
}

impl<'a> Saved<'a> {
    pub fn new(crawl: &'a CrawlResult, issues: &'a [Issue]) -> Self {
        Self {
            tool: NAME.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            format: FORMAT,
            summary: Summary::new(crawl, issues),
            rules: RulesUsed::of(crawl),
            issues: issues.into(),
            crawl: Cow::Borrowed(crawl),
        }
    }

    pub fn write(&self, out: &mut impl Write) -> io::Result<()> {
        serde_json::to_writer_pretty(out, self).map_err(io::Error::from)
    }

    /// The same, compressed.
    pub fn write_packed(&self, out: &mut impl Write) -> io::Result<()> {
        // The links are written one field at a time.
        let mut text = BufWriter::with_capacity(1 << 16, GzEncoder::new(out, COMPRESSION));
        self.write(&mut text)?;
        text.into_inner()?.finish()?;
        Ok(())
    }
}

/// Read a crawl: a `crawl.json`, compressed or not, or the folder that has it.
pub fn read(path: &Path) -> Result<Saved<'static>> {
    let file = if path.is_dir() { &file_in(path) } else { path };
    let bytes = read_up_to(file, SIZE_MAX)?;
    from_bytes(&bytes).with_context(|| format!("could not use {}", file.display()))
}

/// The crawl of a folder: [`FILE`] or, if there is none, [`PACKED_FILE`].
pub fn file_in(dir: &Path) -> PathBuf {
    let packed = dir.join(PACKED_FILE);
    let plain = dir.join(FILE);
    if packed.is_file() && !plain.exists() {
        packed
    } else {
        plain
    }
}

/// Read a crawl from what its file has, compressed or not.
pub fn from_bytes(bytes: &[u8]) -> Result<Saved<'static>> {
    if is_packed(bytes) {
        parse(&unpack(bytes, SIZE_MAX)?)
    } else {
        parse(bytes)
    }
}

pub(crate) fn is_packed(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0x1f, 0x8b])
}

fn read_up_to(file: &Path, most: u64) -> Result<Vec<u8>> {
    let read = || -> io::Result<Vec<u8>> {
        let file = File::open(file)?;
        let mut bytes = Vec::with_capacity(file.metadata()?.len().min(most) as usize);
        file.take(most + 1).read_to_end(&mut bytes)?;
        Ok(bytes)
    };
    let bytes = read().with_context(|| format!("could not read {}", file.display()))?;
    if bytes.len() as u64 > most {
        return Err(too_large(most)).with_context(|| format!("could not use {}", file.display()));
    }
    Ok(bytes)
}

fn unpack(bytes: &[u8], most: u64) -> Result<Vec<u8>> {
    let mut text = Vec::new();
    let read = MultiGzDecoder::new(bytes)
        .take(most + 1)
        .read_to_end(&mut text);
    match read {
        Ok(_) if text.len() as u64 > most => Err(too_large(most)),
        Ok(_) => Ok(text),
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => Err(cut()),
        Err(error) => Err(anyhow!("it is damaged: {error}")),
    }
}

fn too_large(most: u64) -> anyhow::Error {
    anyhow!("it is too large: more than {} GB", most >> 30)
}

fn cut() -> anyhow::Error {
    anyhow!("it is not complete: the file ends half-way")
}

/// What every file has, whatever its format.
#[derive(Deserialize)]
struct Label {
    tool: String,
    version: String,
    #[serde(default)]
    format: u64,
}

impl Label {
    fn check(&self) -> Result<()> {
        let Self {
            tool,
            version,
            format,
        } = self;
        if tool != NAME {
            bail!("it is not a crawl of {BRAND}");
        }
        if *format > u64::from(FORMAT) {
            bail!(
                "{BRAND} {version} wrote it in format {format}, and this version, {}, only \
                 knows up to {FORMAT}. It takes a newer {BRAND} to read it",
                env!("CARGO_PKG_VERSION")
            );
        }
        Ok(())
    }
}

fn parse(text: &[u8]) -> Result<Saved<'static>> {
    // Some editors leave a mark at the beginning.
    let text = text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(text);
    let mut saved: Saved = match serde_json::from_slice(text) {
        Ok(saved) => saved,
        Err(error) => return Err(what_is_wrong(text, &error)),
    };
    Label {
        tool: saved.tool.to_string(),
        version: saved.version.to_string(),
        format: saved.format.into(),
    }
    .check()?;

    let mut seen = HashSet::new();
    let mut urls = saved.crawl.pages.iter().map(|page| page.url.as_str());
    if let Some(twice) = urls.find(|url| !seen.insert(*url)) {
        bail!("it is damaged: {twice} is there twice");
    }
    check_names(&saved)?;
    if saved.format == 0 {
        saved.rules = RulesUsed::of_version_0_1(&saved.crawl);
        for issue in saved.issues.to_mut() {
            if let Detail::Redirects(Finding::Loop { redirect_path }) = &issue.data {
                let about = loop_of(redirect_path).filter(|url| *url != issue.url);
                issue.about = about.map(String::from);
            }
        }
    } else if saved.rules.run.is_empty() {
        bail!("it is damaged: it does not say which rules were used");
    }
    Ok(saved)
}

/// Refuse what this program never writes where a file has names. They are shown
/// on screen and in the reports, and a file can come from anyone.
fn check_names(saved: &Saved) -> Result<()> {
    let is_name = |name: &str, dash: u8| {
        let fits = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == dash;
        !name.is_empty() && name.bytes().all(fits)
    };
    let rules = &saved.rules;
    let used = rules.run.keys().chain(&rules.not_run);
    let mut codes = used.chain(saved.issues.iter().map(|issue| &issue.code));
    if let Some(code) = codes.find(|code| !is_name(code, b'-')) {
        bail!("it is damaged: {code:?} is not the code of a rule");
    }
    if let Some(name) = rules.limits.keys().find(|name| !is_name(name, b'_')) {
        bail!("it is damaged: {name:?} is not the name of a limit");
    }
    let seed = &saved.crawl.seed;
    if !Url::parse(seed).is_ok_and(|url| url.has_host()) {
        bail!("it is damaged: {seed:?}, where it started, is not a URL");
    }
    Ok(())
}

/// Why `text` cannot be read, in words that say what to do about it.
fn what_is_wrong(text: &[u8], error: &serde_json::Error) -> anyhow::Error {
    // What a later format has may not make sense here, but it says its number.
    match serde_json::from_slice::<Label>(text) {
        Ok(label) => match label.check() {
            Err(problem) => problem,
            Ok(()) => anyhow!("it is damaged: {error}"),
        },
        Err(_) if text.trim_ascii().is_empty() => anyhow!("it is empty"),
        Err(unlabelled) => match unlabelled.classify() {
            Category::Eof => cut(),
            Category::Data => anyhow!("it is not a crawl of {BRAND}"),
            _ => anyhow!("it is not a crawl of {BRAND}: {unlabelled}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::checks::analyze;
    use crate::checks::testing::{crawl, good, link, redirect, status};
    use crate::explanations::Lang;

    /// Written by the program that was published as 0.1.0.
    const OLD: &[u8] = include_bytes!("../tests/files/crawl-0.1.0.json");

    fn sample() -> CrawlResult {
        let at = |path: &str| format!("https://a.com{path}");
        let mut home = good(&at("/"));
        home.depth = Some(0);
        let html = home.html.as_mut().unwrap();
        html.title = Some("Quotes \" \\ and \u{2028} and emoji 🦀 in a title".into());
        html.canonical = None;
        html.canonical_count = 0;
        let mut dead = status(&at("/dead"), 200);
        dead.status = None;
        dead.error = Some("timed out".into());
        let pages = vec![
            home,
            good(&at("/a")),
            status(&at("/gone"), 404),
            dead,
            redirect(&at("/in"), &at("/2")),
            redirect(&at("/1"), &at("/2")),
            redirect(&at("/2"), &at("/1")),
        ];
        let to = ["/a", "/gone", "/dead", "/in"];
        crawl(pages, to.map(|to| link(&at("/"), &at(to))).into())
    }

    fn written(crawl: &CrawlResult) -> Vec<u8> {
        let mut text = Vec::new();
        Saved::new(crawl, &analyze(crawl)).write(&mut text).unwrap();
        text
    }

    /// The sample, changed by hand.
    fn changed(change: impl FnOnce(&mut Value)) -> Vec<u8> {
        let mut json = serde_json::from_slice(&written(&sample())).unwrap();
        change(&mut json);
        serde_json::to_vec(&json).unwrap()
    }

    fn refused(text: &[u8]) -> String {
        format!("{:#}", parse(text).expect_err("it is refused"))
    }

    #[test]
    fn nothing_is_lost_on_the_way() {
        let crawl = sample();
        let issues = analyze(&crawl);
        let text = written(&crawl);
        let read = parse(&text).unwrap();
        assert_eq!(read.format, FORMAT);
        assert_eq!(read.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(*read.issues, issues);
        for issue in read.issues.iter() {
            assert!(!matches!(issue.data, Detail::Unknown(_)), "{issue:?}");
        }
        let mut again = Vec::new();
        read.write(&mut again).unwrap();
        assert_eq!(String::from_utf8(again), String::from_utf8(text));
    }

    #[test]
    fn a_file_of_the_first_version() {
        let read = parse(OLD).unwrap();
        assert_eq!((read.format, &*read.version), (0, "0.1.0"));
        assert_eq!(read.summary.urls, read.crawl.pages.len());
        assert!(!read.issues.is_empty());
        // Everything it found can be said in both languages.
        for issue in read.issues.iter() {
            assert!(!matches!(issue.data, Detail::Unknown(_)), "{issue:?}");
            assert_eq!(issue.data.phrase(Lang::En), issue.detail);
        }
        // What it had not learnt yet was not looked for.
        assert_eq!(read.rules.run["broken-page"], 1);
        assert!(!read.rules.run.contains_key("thin-content"));
        assert!(!read.rules.not_run.iter().any(|code| code == "thin-content"));
        assert_eq!(read.rules.run.len() + read.rules.not_run.len(), 38);
        assert_eq!(read.rules.limits["title_max"], 60);
        // Two redirects lead into the same loop, which is one problem.
        let loops = read.issues.iter().filter(|i| i.code == "redirect-loop");
        let keys: Vec<_> = loops.map(Issue::key).collect();
        assert!(keys.len() > 1, "{keys:?}");
        assert!(keys.iter().all(|key| key.ends_with("/loop/1")), "{keys:?}");
        // And it can be written in the format of now, without claiming to be so.
        let mut again = Vec::new();
        read.write(&mut again).unwrap();
        let again: Value = serde_json::from_slice(&again).unwrap();
        assert_eq!(again.get("format"), None);
    }

    /// The limits of 0.1.0 are written by hand: they are what it did, even if
    /// one day the default ones are others.
    #[test]
    fn the_limits_of_the_first_version_have_known_names() {
        let read = parse(OLD).unwrap();
        for name in read.rules.limits.keys() {
            assert!(limits().any(|limit| limit.name == name), "{name}");
        }
    }

    #[test]
    fn a_file_cut_anywhere_is_an_error() {
        for text in [&*written(&sample()), OLD] {
            let whole = text.trim_ascii_end().len();
            let every = (whole / 400).max(1);
            for end in (0..whole).step_by(every).chain(whole - 40..whole) {
                let problem = refused(&text[..end]);
                let expected = if end == 0 {
                    "it is empty"
                } else {
                    "it is not complete: the file ends half-way"
                };
                assert_eq!(problem, expected, "cut at {end}");
            }
        }
    }

    /// Any byte that changes gives another crawl or an error, never a panic.
    #[test]
    fn a_damaged_file_does_not_panic() {
        let text = written(&sample());
        for at in (0..text.len()).step_by(7) {
            for byte in [b'"', b'}', b'9', b'-', 0, 0xff] {
                let mut text = text.clone();
                text[at] = byte;
                let _ = parse(&text);
            }
        }
    }

    /// Names that end in a page or on a screen.
    #[test]
    fn a_name_that_is_not_one_is_refused() {
        const BAD: &str = "x\"><h1 id=INJECTED>hacked</h1><img src=x onerror=alert(1)>";
        for bad in [
            BAD,
            "",
            "Broken-page",
            "broken page",
            "\u{1b}[31m",
            "página",
        ] {
            let is_not = |what: &str| format!("it is damaged: {bad:?} is not the {what}");
            for change in [
                |json: &mut Value, bad: &str| json["rules"]["run"][bad] = json!(1),
                |json: &mut Value, bad: &str| json["rules"]["not_run"] = json!([bad]),
                |json: &mut Value, bad: &str| json["issues"][0]["code"] = json!(bad),
            ] {
                let problem = refused(&changed(|json| change(json, bad)));
                assert_eq!(problem, is_not("code of a rule"));
            }
            let limit = changed(|json| json["rules"]["limits"][bad] = json!(1));
            assert_eq!(refused(&limit), is_not("name of a limit"));
            let seed = changed(|json| json["crawl"]["seed"] = json!(bad));
            assert!(refused(&seed).contains("is not a URL"));
        }
        // The ones of a later version are fine.
        let later = changed(|json| {
            json["rules"]["run"]["wcag-2-contrast"] = json!(1);
            json["rules"]["limits"]["contrast_2"] = json!(1);
            json["issues"][0]["code"] = json!("wcag-2-contrast");
        });
        assert!(parse(&later).is_ok());
    }

    #[test]
    fn what_is_not_a_crawl_is_refused() {
        for foreign in [
            "{}",
            "[]",
            "null",
            "12",
            r#"{"name": "crawlroad", "version": "1.0.0"}"#,
            r#"{"tool": "another", "version": "3.1", "issues": []}"#,
            r#"{"tool": 7, "version": "3.1"}"#,
        ] {
            assert_eq!(
                refused(foreign.as_bytes()),
                "it is not a crawl of Crawlroad",
                "{foreign}"
            );
        }
        for other in [
            "url,status\nhttps://a.com/,200",
            "<!doctype html>",
            "\u{1}\u{2}",
        ] {
            let problem = refused(other.as_bytes());
            assert!(
                problem.starts_with("it is not a crawl of Crawlroad: "),
                "{problem}"
            );
        }
        assert_eq!(refused(b" \r\n"), "it is empty");
        // Brackets without end do not fill the stack.
        refused(&b"[".repeat(1_000_000));
        let deep = changed(|json| json["tool"] = json!("crawlroad"));
        let deep = String::from_utf8(deep).unwrap();
        let brackets = "[".repeat(200_000);
        refused(
            deep.replacen('{', &format!("{{\"new\":{brackets},"), 1)
                .as_bytes(),
        );
    }

    #[test]
    fn a_later_format_is_refused_even_if_it_makes_no_sense_here() {
        let expected = format!(
            "Crawlroad 9.1.0 wrote it in format 2, and this version, {}, only knows up to 1. \
             It takes a newer Crawlroad to read it",
            env!("CARGO_PKG_VERSION")
        );
        let same = changed(|json| {
            json["format"] = json!(2);
            json["version"] = json!("9.1.0");
        });
        assert_eq!(refused(&same), expected);
        let other = br#"{"tool": "crawlroad", "version": "9.1.0", "format": 2, "pages": 3}"#;
        assert_eq!(refused(other), expected);
        for strange in [json!(-1), json!("1"), json!(1.5), json!(null)] {
            refused(&changed(|json| json["format"] = strange));
        }
        // More than fits.
        refused(&changed(|json| json["format"] = json!(u64::MAX)));
    }

    /// What would make two crawls look different, or the same, without being so.
    #[test]
    fn what_is_missing_is_an_error() {
        type Change = fn(&mut Value);
        let changes: [(&str, Change); 9] = [
            ("rules", |json| {
                drop(json.as_object_mut().unwrap().remove("rules"))
            }),
            ("status", |json| {
                remove(&mut json["crawl"]["pages"][1], "status")
            }),
            ("html", |json| {
                remove(&mut json["crawl"]["pages"][1], "html")
            }),
            ("title", |json| {
                remove(&mut json["crawl"]["pages"][1]["html"], "title")
            }),
            ("max_depth", |json| {
                remove(&mut json["crawl"]["settings"], "max_depth")
            }),
            ("truncated", |json| remove(&mut json["crawl"], "truncated")),
            ("pages", |json| remove(&mut json["crawl"], "pages")),
            ("code", |json| remove(&mut json["issues"][0], "code")),
            ("status", |json| {
                json["crawl"]["pages"][1]["status"] = json!("200")
            }),
        ];
        fn remove(of: &mut Value, field: &str) {
            assert!(
                of.as_object_mut().unwrap().remove(field).is_some(),
                "{field}"
            );
        }
        for (field, change) in changes {
            let problem = refused(&changed(change));
            assert!(problem.starts_with("it is damaged: "), "{field}: {problem}");
        }
        let twice = changed(|json| {
            let pages = json["crawl"]["pages"].as_array_mut().unwrap();
            pages.push(pages[1].clone());
        });
        assert_eq!(
            refused(&twice),
            "it is damaged: https://a.com/a is there twice"
        );
    }

    #[test]
    fn a_way_of_crawling_that_is_not_known_is_an_error() {
        let text = changed(|json| json["crawl"]["settings"]["mode"] = json!("dream"));
        assert!(refused(&text).starts_with("it is damaged: "));
    }

    #[test]
    fn what_a_later_version_adds_is_left_out() {
        let mut first = String::new();
        let text = changed(|json| {
            json["mood"] = json!({"new": [1, 2]});
            json["crawl"]["weather"] = json!("sunny");
            json["crawl"]["pages"][0]["smell"] = json!(null);
            json["crawl"]["pages"][1]["html"]["sound"] = json!(3.5);
            json["crawl"]["edges"][0]["weight"] = json!(1);
            json["rules"]["run"]["new-rule"] = json!(4);
            json["rules"]["limits"]["new_max"] = json!(9);
            let issue = &mut json["issues"][0];
            issue["code"] = json!("new-rule");
            issue["detail"] = json!("something never seen");
            issue["data"] = json!({"never": "seen", "count": 2});
            first = issue["url"].as_str().unwrap().into();
        });
        let read = parse(&text).unwrap();
        assert_eq!(read.crawl.pages.len(), sample().pages.len());
        assert_eq!(read.rules.run["new-rule"], 4);
        let issue = &read.issues[0];
        assert_eq!((&*issue.code, issue.key()), ("new-rule", &*first));
        // It is kept as it came, and said as the other version said it.
        assert_eq!(
            issue.data,
            Detail::Unknown(json!({"never": "seen", "count": 2}))
        );
        for lang in [Lang::En, Lang::Es] {
            let said = issue.parts(lang);
            assert_eq!(
                said,
                [crate::detail::Part::Text("something never seen".into())]
            );
        }
    }

    #[test]
    fn the_mark_that_some_editors_add_does_not_matter() {
        let text = [&b"\xef\xbb\xbf"[..], &written(&sample())].concat();
        assert!(parse(&text).is_ok());
    }

    #[test]
    fn a_compressed_crawl_is_the_same_crawl() {
        let crawl = sample();
        let issues = analyze(&crawl);
        let saved = Saved::new(&crawl, &issues);
        let mut packed = Vec::new();
        saved.write_packed(&mut packed).unwrap();
        let text = written(&crawl);
        assert!(packed.len() * 3 < text.len(), "{}", packed.len());
        let mut again = Vec::new();
        let read = from_bytes(&packed).unwrap();
        read.write(&mut again).unwrap();
        assert!(again == text);
        assert!(from_bytes(&text).is_ok());

        let refused = |bytes: &[u8]| {
            let error = from_bytes(bytes).expect_err("it is refused");
            format!("{error:#}")
        };
        for end in (10..packed.len()).step_by(37).chain([packed.len() - 1]) {
            assert_eq!(
                refused(&packed[..end]),
                "it is not complete: the file ends half-way",
                "cut at {end}"
            );
        }
        // Any byte that changes gives an error, never a panic: gzip has a sum.
        for at in (10..packed.len()).step_by(11) {
            let mut bad = packed.clone();
            bad[at] ^= 0x55;
            refused(&bad);
        }
    }

    #[test]
    fn a_small_file_does_not_fill_the_memory() {
        let mut bomb = GzEncoder::new(Vec::new(), Compression::best());
        bomb.write_all(&vec![b' '; 5_000_000]).unwrap();
        let bomb = bomb.finish().unwrap();
        assert!(bomb.len() < 20_000);
        let error = unpack(&bomb, 1_000_000).unwrap_err().to_string();
        assert!(error.starts_with("it is too large"), "{error}");
        assert_eq!(unpack(&bomb, 5_000_000).unwrap().len(), 5_000_000);
    }

    #[test]
    fn errors_have_the_name_of_the_file() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/files");
        assert!(read(&folder.join("crawl-0.1.0.json")).is_ok());
        // The folder of a crawl is enough, if there is one in it.
        let error = format!("{:#}", read(&folder).unwrap_err());
        assert!(
            error.starts_with("could not read ") && error.contains(FILE),
            "{error}"
        );
        let this = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let error = format!("{:#}", read(&this).unwrap_err());
        assert!(
            error.starts_with("could not use ") && error.contains("Cargo.toml: it is not a crawl"),
            "{error}"
        );
    }

    #[test]
    fn the_rules_that_could_not_look_are_told_apart() {
        let used = |change: fn(&mut CrawlResult)| {
            let mut crawl = sample();
            change(&mut crawl);
            let used = RulesUsed::of(&crawl);
            assert_eq!(used.run.len() + used.not_run.len(), RULES.len());
            used.not_run
        };
        let not_run = used(|_| {});
        // Nothing was asked of the external links, and nobody asked for robots.txt
        // nor for a page that does not exist.
        assert_eq!(
            not_run,
            ["broken-external-link", "no-404-status", "no-robots-txt"]
        );
        let lost = |change| {
            let mut lost = used(change);
            lost.retain(|code| !not_run.contains(code));
            lost
        };
        assert_eq!(
            lost(|c| c.settings.disabled_rules = vec!["noindex".into()]),
            ["noindex"]
        );
        assert_eq!(
            lost(|c| c.truncated = true),
            [
                "broken-resource",
                "orphan-page",
                "few-inlinks",
                "only-nofollow-links",
                "short-cache"
            ]
        );
        assert_eq!(
            lost(|c| c.sitemaps[0].status = Some(500)),
            [
                "noindex-in-sitemap",
                "sitemap-non-200",
                "orphan-page",
                "not-in-sitemap"
            ]
        );
        assert!(lost(|c| c.settings.max_depth = Some(2)).contains(&"deep-page".into()));
        assert!(
            lost(|c| c.settings.mode = crate::config::Mode::List).contains(&"few-inlinks".into())
        );
    }
}
