//! What the page asks for, turned into a crawl or into the reason why not.
//!
//! Nothing that is written here can be repeated in an error: an address can
//! have a password, and a header is one.

use std::time::Duration;

use regex::Regex;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use url::Url;

use super::reply::Refusal;
use crate::config::{Config, Mode, Settings};
use crate::config_file::{CONFIG_FILE, ConfigFile};
use crate::kept::{Brief, Kept};
use crate::list::{self, BadLine};
use crate::own_headers::OwnHeaders;
use crate::urls;

/// Requests at the same time. More than these do not make a crawl faster, and
/// are not what a site expects from one visitor.
pub const AT_ONCE_MAX: usize = 50;
const PAUSE_MAX: u64 = 600_000;
const PATTERNS_MAX: usize = 200;

/// The fields of an object, taken one by one. The one that is wrong is named,
/// and what it had is not.
pub struct Fields(Map<String, Value>);

impl Fields {
    pub fn new(body: &[u8]) -> Result<Self, Refusal> {
        match serde_json::from_slice(body) {
            Ok(Value::Object(fields)) => Ok(Self(fields)),
            _ => Err(Refusal::new("bad_request")),
        }
    }

    /// `null` is the same as not being there.
    pub fn take<T: DeserializeOwned>(&mut self, name: &str) -> Result<Option<T>, Refusal> {
        match self.0.remove(name) {
            None | Some(Value::Null) => Ok(None),
            Some(value) => match serde_json::from_value(value) {
                Ok(value) => Ok(Some(value)),
                Err(_) => Err(Refusal::of("bad_value", name)),
            },
        }
    }

    /// There has to be nothing left.
    pub fn end(self) -> Result<(), Refusal> {
        match self.0.keys().next() {
            None => Ok(()),
            Some(name) => {
                let name: String = name.chars().take(40).collect();
                Err(Refusal::of("bad_request", &name))
            }
        }
    }
}

/// The options that the page starts with.
pub fn defaults() -> Value {
    let cfg = Config::new(Url::parse("https://example.com").expect("it is a URL"));
    json!({
        "what": "site",
        "list": "",
        "max_urls": cfg.max_pages,
        "max_depth": cfg.max_depth,
        "only": [],
        "skip": [],
        "include": [],
        "exclude": [],
        "subdomains": cfg.include_subdomains,
        "at_once": cfg.concurrency,
        "pause_ms": cfg.delay.as_millis() as u64,
        "timeout_secs": cfg.timeout.as_secs(),
        "sitemaps": cfg.use_sitemaps,
        "resources": cfg.check_resources,
        "external": cfg.check_external,
        "robots": cfg.respect_robots,
        "user": "",
        "password": "",
        "headers": "",
        "user_agent": cfg.user_agent,
    })
}

/// The options that repeat a crawl, and what has to be written again because it
/// was not kept: `password`, `headers`, `list` and `config`.
pub fn again(brief: &Brief, kept: &Kept) -> Value {
    let settings = &brief.settings;
    let mut missing = Vec::new();
    if settings.credentials {
        missing.push("password");
    }
    if !settings.headers.is_empty() {
        missing.push("headers");
    }
    if settings.mode == Mode::List {
        missing.push("list");
    }
    let file = kept.site_folder(&brief.seed).join(CONFIG_FILE);
    if settings.config_file && !file.is_file() {
        missing.push("config");
    }
    let mut options = json!({
        "address": brief.seed,
        "what": settings.mode,
        "max_urls": settings.max_pages,
        "max_depth": settings.max_depth,
        "include": settings.include,
        "exclude": settings.exclude,
        "subdomains": settings.include_subdomains,
        "at_once": settings.concurrency.clamp(1, AT_ONCE_MAX),
        "pause_ms": settings.delay_ms.min(PAUSE_MAX),
        "timeout_secs": settings.timeout_secs,
        "sitemaps": settings.use_sitemaps,
        "resources": settings.check_resources || settings.mode != Mode::Site,
        "external": settings.check_external,
        "robots": settings.respect_robots,
    });
    // The one of each version says its number: it is not something chosen.
    let is_usual = settings.user_agent.contains(crate::REPOSITORY);
    if !is_usual {
        options["user_agent"] = json!(settings.user_agent);
    }
    json!({"options": options, "missing": missing, "headers": settings.headers})
}

/// The crawl that the page describes.
pub fn config(fields: &mut Fields, kept: &Kept) -> Result<Config, Refusal> {
    let address: String = fields.take("address")?.unwrap_or_default();
    if address.trim().is_empty() {
        return Err(Refusal::of("no_address", "address"));
    }
    let seed = urls::parse_start(&address);
    let mut seed = seed.map_err(|_| Refusal::of("bad_address", "address"))?;
    set_password(fields, &mut seed)?;
    let mut cfg = Config::new(seed);

    // First the settings file, as on the command line.
    let folder = kept.site_folder(cfg.seed.as_str());
    let file = folder.join(CONFIG_FILE);
    if file.is_file() {
        let read = ConfigFile::load(Some(&file));
        let read = read.map_err(|error| {
            // Without the folder of the user, that is not news to anybody.
            let detail = format!("{:#}", error.root_cause());
            Refusal::new("bad_config").with("detail", detail)
        })?;
        if let Some(read) = read {
            read.apply(&mut cfg);
        }
    }

    if let Some(what) = fields.take("what")? {
        cfg.mode = what;
    }
    let number = |fields: &mut Fields, name, least: u64, most: u64| match fields.take(name)? {
        Some(n) if !(least..=most).contains(&n) => Err(Refusal::of("bad_value", name)
            .with("least", least)
            .with("most", most)),
        n => Ok(n),
    };
    let most = u64::from(u32::MAX);
    if let Some(n) = number(fields, "max_urls", 1, most)? {
        cfg.max_pages = n as usize;
    }
    if let Some(n) = number(fields, "max_depth", 0, most)? {
        cfg.max_depth = Some(n as u32);
    }
    if let Some(n) = number(fields, "at_once", 1, AT_ONCE_MAX as u64)? {
        cfg.concurrency = n as usize;
    }
    if let Some(n) = number(fields, "pause_ms", 0, PAUSE_MAX)? {
        cfg.delay = Duration::from_millis(n);
    }
    if let Some(n) = number(fields, "timeout_secs", 1, 600)? {
        cfg.timeout = Duration::from_secs(n);
    }
    for (name, option) in [
        ("subdomains", &mut cfg.include_subdomains),
        ("sitemaps", &mut cfg.use_sitemaps),
        ("resources", &mut cfg.check_resources),
        ("external", &mut cfg.check_external),
        ("robots", &mut cfg.respect_robots),
    ] {
        if let Some(value) = fields.take(name)? {
            *option = value;
        }
    }
    if let Some(name) = fields.take::<String>("user_agent")?
        && !name.trim().is_empty()
    {
        let name = name.trim();
        if name.len() > 1000 || name.contains(|c: char| c.is_control() || !c.is_ascii()) {
            return Err(Refusal::of("bad_value", "user_agent"));
        }
        cfg.user_agent = name.into();
    }

    cfg.include = patterns(fields, "only", "include")?;
    // What the settings file leaves out goes on being left out.
    for pattern in patterns(fields, "skip", "exclude")? {
        let is_it = |other: &Regex| other.as_str() == pattern.as_str();
        if !cfg.exclude.iter().any(is_it) {
            cfg.exclude.push(pattern);
        }
    }

    let headers: Option<String> = fields.take("headers")?;
    cfg.headers = OwnHeaders::from_text(&headers.unwrap_or_default())
        .map_err(|(line, _)| Refusal::of("bad_header", "headers").with("line", line))?;
    if cfg.headers.has_authorization() && cfg.has_credentials() {
        return Err(Refusal::of("two_passwords", "headers"));
    }

    let list: Option<String> = fields.take("list")?;
    if cfg.mode != Mode::Site {
        // As the options of the command line: what cannot be done is not left
        // out without a word.
        let is_list = cfg.mode == Mode::List;
        for (name, is_there) in [
            ("max_depth", cfg.max_depth.is_some()),
            ("external", cfg.check_external),
            ("include", is_list && !cfg.include.is_empty()),
        ] {
            if is_there {
                return Err(Refusal::of("not_with_this", name));
            }
        }
        // Without them there is nothing to ask for.
        cfg.use_sitemaps |= !is_list;
    }
    if cfg.mode == Mode::List {
        let found = list::from_text(&list.unwrap_or_default(), &cfg.seed, cfg.include_subdomains);
        cfg.list = found.map_err(|error| match error.downcast_ref::<BadLine>() {
            Some(bad) if bad.is_elsewhere => {
                Refusal::of("list_elsewhere", "list").with("line", bad.number)
            }
            Some(bad) => Refusal::of("bad_list", "list").with("line", bad.number),
            None => Refusal::of("empty_list", "list"),
        })?;
        cfg.exclude.clear();
    }
    Ok(cfg)
}

/// The user and the password, that go in the URL as if it had come with them.
fn set_password(fields: &mut Fields, seed: &mut Url) -> Result<(), Refusal> {
    let text = |name| fields.take::<String>(name).map(Option::unwrap_or_default);
    let [user, password] = ["user", "password"].map(text);
    let (user, password) = (user?, password?);
    if !user.is_empty() || !password.is_empty() {
        let password = Some(&*password).filter(|password| !password.is_empty());
        let set = seed.set_username(&user).and(seed.set_password(password));
        set.map_err(|()| Refusal::of("bad_value", "user"))?;
    }
    Ok(())
}

/// `plain` has texts that a URL contains, and `exact` regular expressions.
fn patterns(fields: &mut Fields, plain: &str, exact: &str) -> Result<Vec<Regex>, Refusal> {
    let mut all = Vec::new();
    for (name, is_plain) in [(plain, true), (exact, false)] {
        let texts: Vec<String> = fields.take(name)?.unwrap_or_default();
        if texts.len() > PATTERNS_MAX {
            return Err(Refusal::of("bad_value", name).with("most", PATTERNS_MAX));
        }
        for (i, text) in texts.iter().enumerate() {
            if text.trim().is_empty() {
                continue;
            }
            let regex = if is_plain {
                Regex::new(&literal(&as_in_a_url(text.trim())))
            } else {
                Regex::new(text)
            };
            let bad = |_| Refusal::of("bad_pattern", name).with("line", i + 1);
            all.push(regex.map_err(bad)?);
        }
    }
    Ok(all)
}

/// `regex::escape` also escapes what needs no escaping, such as the hyphen, and
/// this ends in a command that people read.
fn literal(text: &str) -> String {
    let mut pattern = String::new();
    for c in text.chars() {
        if r"\.+*?()|[]{}^$".contains(c) {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern
}

/// Somebody writes `camión` and the URL has `cami%C3%B3n`.
fn as_in_a_url(text: &str) -> String {
    let mut written = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_graphic() {
            written.push(char::from(byte));
        } else {
            written.push_str(&format!("%{byte:02X}"));
        }
    }
    written
}

/// What will be done, for the sentence of the page and the command. Nothing in
/// it is private: see [`Settings`].
pub fn told(cfg: &Config) -> Value {
    let settings = Settings::new(cfg);
    let seed = urls::normalize(cfg.seed.clone());
    json!({
        "address": seed.as_str(),
        "site": crate::kept::site(seed.as_str()),
        "command": settings.command(&seed),
        "config": settings.config_file_text(),
        "settings": settings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(options: Value) -> Result<Config, Value> {
        let kept = Kept::new(std::env::temp_dir().join("crawlroad-nothing-here"));
        let mut fields = Fields::new(options.to_string().as_bytes()).unwrap();
        let cfg = config(&mut fields, &kept).and_then(|cfg| fields.end().map(|()| cfg));
        cfg.map_err(Refusal::into_json)
    }

    #[test]
    fn the_defaults_are_the_ones_of_the_command_line() {
        let mut options = defaults();
        options["address"] = json!("example.com");
        let seed = Url::parse("https://example.com").unwrap();
        let usual = Settings::new(&Config::new(seed));
        for options in [options, json!({"address": " example.com "})] {
            assert_eq!(Settings::new(&asked(options).unwrap()), usual);
        }
    }

    #[test]
    fn everything_can_be_asked_for() {
        let cfg = asked(json!({
            "address": "http://a.com/blog/", "max_urls": 7, "max_depth": 2,
            "only": ["/blog/", "?a=1", "camión"], "include": ["^x$"],
            "skip": ["a.b"], "exclude": ["^z"], "subdomains": true,
            "at_once": 2, "pause_ms": 500, "timeout_secs": 3, "sitemaps": false,
            "resources": false, "external": true, "robots": false,
            "user": "ana", "password": "s3 cret", "headers": "X-A: 1\nCookie: b=2",
            "user_agent": "Me/1.0",
        }))
        .unwrap();
        assert_eq!(cfg.seed.as_str(), "http://ana:s3%20cret@a.com/blog/");
        assert_eq!((cfg.max_pages, cfg.max_depth), (7, Some(2)));
        assert!(cfg.passes_filters("http://a.com/blog/2"));
        assert!(cfg.passes_filters("http://a.com/?a=1"));
        assert!(cfg.passes_filters("http://a.com/cami%C3%B3n"));
        assert!(!cfg.passes_filters("http://a.com/other"));
        assert!(!cfg.passes_filters("http://a.com/blog/a.b"));
        assert_eq!(cfg.headers.names(), ["X-A", "Cookie"]);
        assert_eq!((cfg.concurrency, cfg.delay.as_millis()), (2, 500));
        assert!(cfg.include_subdomains && cfg.check_external);
        assert!(!cfg.use_sitemaps && !cfg.check_resources && !cfg.respect_robots);
        assert_eq!(cfg.user_agent, "Me/1.0");
        for text in [r"\.+*?()|[]{}^$", "a-b#c&d~e%"] {
            assert!(
                Regex::new(&format!("^{}$", literal(text)))
                    .unwrap()
                    .is_match(text)
            );
        }
        let told = told(&cfg).to_string();
        for private in ["ana", "s3", "b=2"] {
            assert!(!told.contains(private), "{told}");
        }

        let list = asked(json!({
            "address": "a.com", "what": "list", "list": "/a\nhttps://a.com/b\n",
        }));
        assert_eq!(list.unwrap().list.len(), 2);
        let sitemap = asked(json!({"address": "a.com", "what": "sitemap"}));
        assert_eq!(sitemap.unwrap().mode, Mode::Sitemap);
    }

    #[test]
    fn what_is_wrong_is_told_without_repeating_it() {
        let secret = "s3cret";
        for (options, code, field) in [
            (json!({}), "no_address", "address"),
            (json!({"address": "  "}), "no_address", "address"),
            (
                json!({"address": format!("ftp://a:{secret}@a.com")}),
                "bad_address",
                "address",
            ),
            (
                json!({"address": format!("https://a:{secret}@")}),
                "bad_address",
                "address",
            ),
            (json!({"address": [secret]}), "bad_value", "address"),
            (json!({"what": secret}), "bad_value", "what"),
            (json!({"max_urls": 0}), "bad_value", "max_urls"),
            (json!({"max_urls": -1}), "bad_value", "max_urls"),
            (json!({"at_once": 5000}), "bad_value", "at_once"),
            (json!({"password": {"a": secret}}), "bad_value", "password"),
            (
                json!({"user_agent": "a\r\nb: c"}),
                "bad_value",
                "user_agent",
            ),
            (
                json!({"headers": format!("A: 1\n{secret}")}),
                "bad_header",
                "headers",
            ),
            (
                json!({"headers": format!("Host: {secret}")}),
                "bad_header",
                "headers",
            ),
            (json!({"headers": "@Cargo.toml"}), "bad_header", "headers"),
            (
                json!({"user": "a", "headers": format!("Authorization: {secret}")}),
                "two_passwords",
                "headers",
            ),
            (
                json!({"exclude": [format!("({secret}")]}),
                "bad_pattern",
                "exclude",
            ),
            (json!({"what": "list"}), "empty_list", "list"),
            (
                json!({"what": "list", "list": format!("/a\n:{secret}")}),
                "bad_list",
                "list",
            ),
            (
                json!({"what": "list", "list": format!("/a\nhttps://a:{secret}@b.com")}),
                "list_elsewhere",
                "list",
            ),
            (
                json!({"what": "list", "list": "/a", "external": true}),
                "not_with_this",
                "external",
            ),
            (
                json!({"what": "sitemap", "max_depth": 2}),
                "not_with_this",
                "max_depth",
            ),
            (json!({"output": "C:\\x"}), "bad_request", "output"),
        ] {
            let mut options = options;
            if code != "no_address" {
                let has = options.as_object_mut().unwrap();
                has.entry("address").or_insert(json!("a.com"));
            }
            let error = asked(options.clone()).expect_err("it is refused");
            assert_eq!(error["code"], code, "{options}");
            assert_eq!(error["field"], field, "{options}");
            assert!(!error.to_string().contains(secret), "{error}");
        }
        let line = asked(json!({"address": "a.com", "headers": "A: 1\n\nB"}));
        assert_eq!(line.err().unwrap()["line"], 3);
    }
}
