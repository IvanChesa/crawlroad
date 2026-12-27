use std::borrow::Cow;
use std::sync::LazyLock;
use std::time::Duration;

use regex::Regex;
use reqwest::{Client, RequestBuilder};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::config_file::CONFIG_FILE;
use crate::extract::{Extraction, Spec};
use crate::limits::Limits;
use crate::own_headers::{HEADERS_FILE, OwnHeaders};
use crate::saved::present;
use crate::{NAME, REPOSITORY};

/// Token matched against `User-agent:` lines in robots.txt.
pub const ROBOTS_AGENT: &str = NAME;

pub fn default_user_agent() -> String {
    format!("{NAME}/{} (+{REPOSITORY})", env!("CARGO_PKG_VERSION"))
}

/// The usual name of a list of URLs, for the command that repeats a crawl.
pub(crate) const LIST_FILE: &str = "urls.txt";

/// Which pages are asked for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// The ones that the links lead to, from the start URL.
    #[default]
    Site,
    /// Only the ones in [`Config::list`].
    List,
    /// Only the ones in the sitemaps.
    Sitemap,
}

impl Mode {
    /// When links are not followed, the crawl does not know how the site is
    /// joined, nor which pages it does not have.
    pub fn follows_links(self) -> bool {
        self == Mode::Site
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    /// Where the crawl starts. Its host defines what counts as "internal".
    /// A user name and password in it are sent to its origin and are not
    /// recorded anywhere.
    pub seed: Url,
    pub mode: Mode,
    /// The URLs of [`Mode::List`], normalised.
    pub list: Vec<Url>,
    /// Headers to add to the requests, only for the origin of `seed`.
    pub headers: OwnHeaders,
    /// Fields to take from every page.
    pub extract: Extraction,
    /// Requests in flight at the same time.
    pub concurrency: usize,
    /// Minimum time between two requests to the same host.
    pub delay: Duration,
    /// Stop after fetching this many internal URLs.
    pub max_pages: usize,
    /// Do not follow links deeper than this many clicks from the seed.
    pub max_depth: Option<u32>,
    /// Total time allowed for one request.
    pub timeout: Duration,
    pub user_agent: String,
    /// Obey robots.txt (rules and crawl-delay).
    pub respect_robots: bool,
    /// Read the XML sitemaps and compare them with what the crawl finds.
    pub use_sitemaps: bool,
    /// Also request external link targets to see whether they are broken.
    pub check_external: bool,
    /// Request the style sheets, scripts and fonts that the pages load.
    pub check_resources: bool,
    /// Treat subdomains of the seed host as internal.
    pub include_subdomains: bool,
    /// Only follow internal links matching one of these (if any are given).
    pub include: Vec<Regex>,
    /// Never follow internal links matching one of these.
    pub exclude: Vec<Regex>,
    /// HTML bodies are cut at this size.
    pub max_body_bytes: usize,
    /// The numbers the rules compare with.
    pub limits: Limits,
    /// Codes of the rules that are turned off.
    pub disabled_rules: Vec<&'static str>,
    /// A settings file was read. See [`crate::config_file`].
    pub config_file: bool,
}

impl Config {
    pub fn new(seed: Url) -> Self {
        Self {
            seed,
            mode: Mode::default(),
            list: Vec::new(),
            headers: OwnHeaders::default(),
            extract: Extraction::default(),
            concurrency: 5,
            delay: Duration::ZERO,
            max_pages: 10_000,
            max_depth: None,
            timeout: Duration::from_secs(20),
            user_agent: default_user_agent(),
            respect_robots: true,
            use_sitemaps: true,
            check_external: false,
            check_resources: true,
            include_subdomains: false,
            include: Vec::new(),
            exclude: Vec::new(),
            max_body_bytes: 10 * 1024 * 1024,
            limits: Limits::default(),
            disabled_rules: Vec::new(),
            config_file: false,
        }
    }

    /// Whether to look for the pages that no link leads to. With a depth limit,
    /// or following only some links, a page that the crawl did not reach says
    /// nothing about the site. What `exclude` leaves out is usually a small part
    /// of it, and `orphan-page` says so.
    pub fn looks_for_unlinked(&self) -> bool {
        self.mode.follows_links() && self.max_depth.is_none() && self.include.is_empty()
    }

    /// Whether the include/exclude filters let this URL be crawled.
    pub fn passes_filters(&self, url: &str) -> bool {
        if self.exclude.iter().any(|re| re.is_match(url)) {
            return false;
        }
        self.include.is_empty() || self.include.iter().any(|re| re.is_match(url))
    }

    /// Whether the start URL carries a user name or a password.
    pub fn has_credentials(&self) -> bool {
        !self.seed.username().is_empty() || self.seed.password().is_some()
    }

    /// `url` as it has to be requested: with the credentials of the start
    /// URL when it is on the same origin, the way a browser does it.
    pub fn authorized(&self, mut url: Url) -> Url {
        if self.has_credentials() && url.origin() == self.seed.origin() {
            let _ = url.set_username(self.seed.username());
            let _ = url.set_password(self.seed.password());
        }
        url
    }

    /// The request for `url`, with the credentials and the headers that are only
    /// for the origin of the start URL. Every request of a crawl starts here, and
    /// every hop of a redirect is a new one: that is what keeps them from
    /// reaching another place.
    pub(crate) fn request(&self, client: &Client, url: Url) -> RequestBuilder {
        let own = url.origin() == self.seed.origin();
        let request = client.get(self.authorized(url));
        if own {
            request.headers(self.headers.to_send().clone())
        } else {
            request
        }
    }
}

/// How a crawl was run: what is saved with its results and shown in the
/// report. It holds nothing private: no credentials and no paths of this
/// computer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub concurrency: usize,
    pub delay_ms: u64,
    pub max_pages: usize,
    #[serde(deserialize_with = "present")]
    pub max_depth: Option<u32>,
    pub timeout_secs: u64,
    pub user_agent: String,
    pub respect_robots: bool,
    pub use_sitemaps: bool,
    pub check_external: bool,
    /// Version 0.1.0 did not know how to do it.
    #[serde(default)]
    pub check_resources: bool,
    pub include_subdomains: bool,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    /// The start URL came with a user name or a password (not saved).
    pub credentials: bool,
    /// This and what follows are left out when they have nothing to say.
    #[serde(default, skip_serializing_if = "is_site")]
    pub mode: Mode,
    /// URLs in the list of [`Mode::List`].
    #[serde(default, skip_serializing_if = "is_zero")]
    pub list_urls: usize,
    /// The names of the headers that were added. Their values are not saved.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<String>,
    /// The fields that were taken from every page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extract: Vec<Spec>,
    /// A settings file was read.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub config_file: bool,
    /// The limits that are not the default ones.
    #[serde(default, skip_serializing_if = "Limits::is_default")]
    pub limits: Limits,
    /// Codes of the rules that were turned off.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_rules: Vec<Cow<'static, str>>,
}

fn is_site(mode: &Mode) -> bool {
    *mode == Mode::Site
}

fn is_zero(value: &usize) -> bool {
    *value == 0
}

impl Settings {
    pub fn new(cfg: &Config) -> Self {
        let patterns = |list: &[Regex]| {
            list.iter()
                .map(|re| without_credentials(re.as_str()))
                .collect()
        };
        Self {
            concurrency: cfg.concurrency,
            delay_ms: cfg.delay.as_millis() as u64,
            max_pages: cfg.max_pages,
            max_depth: cfg.max_depth,
            timeout_secs: cfg.timeout.as_secs(),
            user_agent: without_credentials(&cfg.user_agent),
            respect_robots: cfg.respect_robots,
            use_sitemaps: cfg.use_sitemaps,
            check_external: cfg.check_external,
            // Without following links, only the pages are asked for.
            check_resources: cfg.check_resources && cfg.mode.follows_links(),
            include_subdomains: cfg.include_subdomains,
            include: patterns(&cfg.include),
            exclude: patterns(&cfg.exclude),
            credentials: cfg.has_credentials(),
            mode: cfg.mode,
            list_urls: cfg.list.len(),
            headers: cfg.headers.names().to_vec(),
            extract: cfg
                .extract
                .specs()
                .map(|spec| Spec {
                    regex: spec.regex.as_deref().map(without_credentials),
                    css: spec.css.as_deref().map(without_credentials),
                    ..spec.clone()
                })
                .collect(),
            config_file: cfg.config_file,
            limits: cfg.limits.clone(),
            disabled_rules: cfg.disabled_rules.iter().map(|&code| code.into()).collect(),
        }
    }

    /// What the settings file has to say for [`Settings::command`] to repeat
    /// the crawl: what has no option of its own. `None` when the command is
    /// enough.
    pub fn config_file_text(&self) -> Option<String> {
        let mut sections = Vec::new();
        if !self.limits.is_default() {
            let limits = self.limits.changed();
            let lines = limits.map(|(name, value)| format!("{name} = {value}\n"));
            sections.push(format!("[limits]\n{}", lines.collect::<String>()));
        }
        if !self.disabled_rules.is_empty() {
            let codes = self.disabled_rules.iter();
            let lines = codes.map(|code| format!("{code} = false\n"));
            sections.push(format!("[rules]\n{}", lines.collect::<String>()));
        }
        if !self.extract.is_empty() {
            let lines = self.extract.iter().map(Spec::line);
            sections.push(format!("[extract]\n{}", lines.collect::<String>()));
        }
        (!sections.is_empty()).then(|| sections.join("\n"))
    }

    /// The command that repeats the crawl of `seed`, together with
    /// [`Settings::config_file_text`] when there is one.
    ///
    /// It is written from the settings, not copied from what was typed, so
    /// that it cannot carry a password or a folder of this computer. The
    /// options that say nothing about the crawl (`--quiet`, `--examples`,
    /// `--fail-on`, `--save-sitemap`) are left out, `--output` always says
    /// `report`, and the files that it needs have their usual names.
    pub fn command(&self, seed: &Url) -> String {
        let default = Settings::new(&Config::new(seed.clone()));
        let mut command = format!(
            "{NAME} {}",
            quoted(crate::urls::normalize(seed.clone()).as_str())
        );
        let mut option = |name: &str, value: Option<String>| {
            command.push(' ');
            command.push_str(name);
            if let Some(value) = value {
                command.push(' ');
                command.push_str(&quoted(&value));
            }
        };
        match self.mode {
            Mode::Site => {}
            Mode::List => option("--list", Some(LIST_FILE.into())),
            Mode::Sitemap => option("--sitemap-only", None),
        }
        if self.concurrency != default.concurrency {
            option("--concurrency", Some(self.concurrency.to_string()));
        }
        if self.delay_ms != default.delay_ms {
            option("--delay", Some(self.delay_ms.to_string()));
        }
        if self.max_pages != default.max_pages {
            option("--max-pages", Some(self.max_pages.to_string()));
        }
        if let Some(depth) = self.max_depth {
            option("--max-depth", Some(depth.to_string()));
        }
        if self.timeout_secs != default.timeout_secs {
            option("--timeout", Some(self.timeout_secs.to_string()));
        }
        if self.user_agent != default.user_agent {
            option("--user-agent", Some(self.user_agent.clone()));
        }
        if !self.respect_robots {
            option("--ignore-robots", None);
        }
        if !self.use_sitemaps {
            option("--no-sitemap", None);
        }
        if self.check_external {
            option("--check-external", None);
        }
        if !self.check_resources && self.mode.follows_links() {
            option("--no-resources", None);
        }
        if self.include_subdomains {
            option("--include-subdomains", None);
        }
        for pattern in &self.include {
            option("--include", Some(pattern.clone()));
        }
        for pattern in &self.exclude {
            option("--exclude", Some(pattern.clone()));
        }
        if !self.headers.is_empty() {
            option("--header", Some(format!("@{HEADERS_FILE}")));
        }
        if self.config_file_text().is_some() {
            option("--config", Some(CONFIG_FILE.into()));
        }
        option("--output", Some("report".into()));
        command
    }
}

/// `text` without the `user:password@` of any URL in it, also when the URL
/// is part of a regular expression.
fn without_credentials(text: &str) -> String {
    static USERINFO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(:\\?/\\?/)[^/\s]*@").expect("valid regex"));
    USERINFO.replace_all(text, "$1").into_owned()
}

/// An argument as it has to be typed in PowerShell or in a Unix shell.
fn quoted(value: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_./:=+%".contains(c);
    if !value.is_empty() && value.chars().all(plain) {
        value.to_string()
    } else {
        // An apostrophe is written differently in each shell. This is the
        // Unix way; it is very rare in a URL or in a pattern.
        format!("'{}'", value.replace('\'', r"'\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(seed: &str) -> Config {
        Config::new(Url::parse(seed).unwrap())
    }

    fn command(cfg: &Config) -> String {
        Settings::new(cfg).command(&cfg.seed)
    }

    /// Site owners write this name in their robots.txt and look for it in
    /// their logs.
    #[test]
    fn it_says_who_it_is() {
        assert_eq!(ROBOTS_AGENT, "crawlroad");
        assert_eq!(
            default_user_agent(),
            concat!(
                "crawlroad/",
                env!("CARGO_PKG_VERSION"),
                " (+https://github.com/IvanChesa/crawlroad)"
            )
        );
    }

    #[test]
    fn command_only_names_what_was_changed() {
        let mut cfg = config("https://example.com");
        assert_eq!(
            command(&cfg),
            "crawlroad https://example.com/ --output report"
        );
        cfg.concurrency = 2;
        cfg.delay = Duration::from_millis(500);
        cfg.max_pages = 50;
        cfg.max_depth = Some(3);
        cfg.timeout = Duration::from_secs(5);
        cfg.user_agent = "My bot/1.0".into();
        cfg.respect_robots = false;
        cfg.use_sitemaps = false;
        cfg.check_external = true;
        cfg.check_resources = false;
        cfg.include_subdomains = true;
        cfg.include = vec![Regex::new("/blog/").unwrap()];
        cfg.exclude = vec![Regex::new(r"\?sort=").unwrap(), Regex::new("it's").unwrap()];
        assert_eq!(
            command(&cfg),
            r"crawlroad https://example.com/ --concurrency 2 --delay 500 --max-pages 50 --max-depth 3 --timeout 5 --user-agent 'My bot/1.0' --ignore-robots --no-sitemap --check-external --no-resources --include-subdomains --include /blog/ --exclude '\?sort=' --exclude 'it'\''s' --output report"
        );
        assert_eq!(
            command(&config("https://example.com/?a=1&b=2")),
            "crawlroad 'https://example.com/?a=1&b=2' --output report"
        );
    }

    #[test]
    fn command_says_when_it_needs_the_settings_file() {
        let mut cfg = config("https://example.com");
        cfg.config_file = true;
        cfg.exclude = vec![Regex::new("/tag/").unwrap()];
        // The option says it all.
        assert_eq!(Settings::new(&cfg).config_file_text(), None);
        assert_eq!(
            command(&cfg),
            "crawlroad https://example.com/ --exclude /tag/ --output report"
        );

        cfg.limits.set(&crate::checks::metadata::TITLE_MAX, 65);
        cfg.disabled_rules = vec!["missing-h1", "noindex"];
        assert_eq!(
            command(&cfg),
            "crawlroad https://example.com/ --exclude /tag/ --config crawlroad.toml --output report"
        );
        let text = Settings::new(&cfg).config_file_text().unwrap();
        assert_eq!(
            text,
            "[limits]\ntitle_max = 65\n\n[rules]\nmissing-h1 = false\nnoindex = false\n"
        );
        // It can be read back.
        let file = crate::config_file::ConfigFile::parse(&text).unwrap();
        assert_eq!(file.limits, cfg.limits);
        assert_eq!(file.disabled_rules, cfg.disabled_rules);
    }

    /// `crawl.json` is a public format: without a settings file, its settings
    /// are the ones it always had.
    #[test]
    fn a_settings_file_only_shows_when_there_is_one() {
        let mut cfg = config("https://example.com");
        let saved = |cfg: &Config| serde_json::to_value(Settings::new(cfg)).unwrap();
        let settings = saved(&cfg);
        for key in ["config_file", "limits", "disabled_rules"] {
            assert_eq!(settings.get(key), None, "{key}");
        }
        cfg.config_file = true;
        cfg.limits.set(&crate::checks::metadata::TITLE_MAX, 65);
        cfg.disabled_rules = vec!["noindex"];
        let settings = saved(&cfg);
        assert_eq!(settings["config_file"], true);
        assert_eq!(settings["limits"], serde_json::json!({"title_max": 65}));
        assert_eq!(settings["disabled_rules"], serde_json::json!(["noindex"]));
    }

    #[test]
    fn credentials_are_never_saved() {
        let mut cfg = config("https://ana:s3cret@example.com/");
        cfg.user_agent = "bot (+https://ana:s3cret@example.com/bot)".into();
        cfg.include = vec![Regex::new(r"^https?://ana:s3cret@example\.com/blog").unwrap()];
        cfg.exclude = vec![Regex::new(r"https:\/\/ana:s3cret@example\.com").unwrap()];
        let settings = Settings::new(&cfg);
        assert!(settings.credentials);
        assert_eq!(settings.include, [r"^https?://example\.com/blog"]);
        assert_eq!(settings.exclude, [r"https:\/\/example\.com"]);
        let saved = format!(
            "{} {}",
            serde_json::to_string(&settings).unwrap(),
            command(&cfg)
        );
        assert!(
            !saved.contains("s3cret") && !saved.contains("ana"),
            "{saved}"
        );
    }

    #[test]
    fn credentials_are_only_sent_to_the_start_origin() {
        let cfg = config("https://ana:s3cret@example.com/");
        let sent = |url: &str| String::from(cfg.authorized(Url::parse(url).unwrap()));
        assert_eq!(
            sent("https://example.com/a"),
            "https://ana:s3cret@example.com/a"
        );
        for other in [
            "http://example.com/a",
            "https://example.com:8443/a",
            "https://blog.example.com/a",
        ] {
            assert_eq!(sent(other), other);
        }
    }
}
