use std::fs;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{Parser, Subcommand, ValueEnum};
use regex::Regex;
use url::Url;

use crawlroad::checks::{self, RULES, Severity};
use crawlroad::config::{Config, Mode};
use crawlroad::config_file::ConfigFile;
use crawlroad::crawler::{self, Progress};
use crawlroad::diff::{self, Diff, Side};
use crawlroad::explanations::Lang;
use crawlroad::kept::Kept;
use crawlroad::list;
use crawlroad::own_headers::OwnHeaders;
use crawlroad::report::{self, changes};
use crawlroad::saved::{self, Saved};
use crawlroad::server::{self, Started};
use crawlroad::suggest::did_you_mean;
use crawlroad::urls;
use crawlroad::{BRAND, NAME};

// The parts of `--help`.
const WHAT: &str = "What to crawl";
const HOW: &str = "How to ask for it";
const RESULTS: &str = "Results";

/// Crawl a website and report its SEO problems: broken links, redirect
/// chains, missing or duplicate titles, sitemap and robots.txt mistakes.
#[derive(Parser, Debug)]
#[command(name = NAME, version, about, max_term_width = 100)]
// `crawlroad <URL>` came first and stays as it was: a command cannot be
// mixed with the options of a crawl, and there is no `help` command.
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
#[command(disable_help_subcommand = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    /// Where to start, e.g. https://example.com. With --list and --sitemap-only,
    /// the site they are for
    #[arg(required = true)]
    url: Option<String>,

    /// Crawl only the URLs of this file, one per line, without following links.
    /// With '-', the ones of the standard input
    #[arg(long, value_name = "FILE", help_heading = WHAT)]
    #[arg(conflicts_with_all = [
        "sitemap_only", "max_depth", "include", "exclude", "check_external", "save_sitemap",
    ])]
    list: Option<PathBuf>,

    /// Crawl only the URLs of the XML sitemaps, without following links
    #[arg(long, help_heading = WHAT)]
    #[arg(conflicts_with_all = ["max_depth", "no_sitemap", "check_external", "save_sitemap"])]
    sitemap_only: bool,

    /// Stop after this many internal URLs
    #[arg(long, default_value_t = 10_000, value_name = "N", help_heading = WHAT)]
    max_pages: usize,

    /// Do not go deeper than this many clicks from the start URL
    #[arg(long, value_name = "N", help_heading = WHAT)]
    max_depth: Option<u32>,

    /// Only follow internal links matching this regex (repeatable)
    #[arg(long, value_name = "REGEX", help_heading = WHAT)]
    include: Vec<Regex>,

    /// Never follow internal links matching this regex (repeatable). Takes the
    /// place of the ones in the settings file
    #[arg(long, value_name = "REGEX", help_heading = WHAT)]
    exclude: Vec<Regex>,

    /// Treat subdomains (blog.example.com) as part of the site
    #[arg(long, help_heading = WHAT)]
    include_subdomains: bool,

    /// Also request external links to find the broken ones
    #[arg(long, help_heading = WHAT)]
    check_external: bool,

    /// Do not request the CSS, the scripts and the fonts of the pages
    #[arg(long, help_heading = WHAT)]
    no_resources: bool,

    /// Do not read the XML sitemaps
    #[arg(long, help_heading = WHAT)]
    no_sitemap: bool,

    /// Crawl URLs that robots.txt disallows, and ignore its crawl-delay
    #[arg(long, help_heading = WHAT)]
    ignore_robots: bool,

    /// Requests in flight at the same time
    #[arg(short, long, default_value_t = 5, value_name = "N", help_heading = HOW)]
    concurrency: usize,

    /// Minimum time between two requests to the same host, in milliseconds
    #[arg(long, default_value_t = 0, value_name = "MS", help_heading = HOW)]
    delay: u64,

    /// Give up on a request after this many seconds
    #[arg(long, default_value_t = 20, value_name = "SECS", help_heading = HOW)]
    timeout: u64,

    /// User-Agent header to send
    #[arg(long, value_name = "UA", help_heading = HOW)]
    user_agent: Option<String>,

    /// Header to add, such as a cookie: 'Name: value', or '@FILE' to read them
    /// from a file, one per line (repeatable). Sent only to the origin of the
    /// URL, and never saved
    #[arg(long, value_name = "HEADER", help_heading = HOW)]
    header: Vec<String>,

    /// Write report.html, pages.csv, links.csv, issues.csv and crawl.json to
    /// this folder
    #[arg(short, long, value_name = "DIR", help_heading = RESULTS)]
    output: Option<PathBuf>,

    /// Say what has changed since an earlier crawl: its crawl.json, or the
    /// folder that has it, which can be the one of --output. Adds changes.html
    /// and changes.csv to the files
    #[arg(long, value_name = "FILE_OR_DIR", help_heading = RESULTS)]
    baseline: Option<PathBuf>,

    /// Write a sitemap with the pages found that can be indexed
    #[arg(long, value_name = "FILE", conflicts_with = "max_depth", help_heading = RESULTS)]
    save_sitemap: Option<PathBuf>,

    /// Language of report.html and of the summary. The CSV files and
    /// crawl.json do not change
    #[arg(long, value_parser = lang_parser(), default_value = "en", value_name = "LANG")]
    #[arg(help_heading = RESULTS)]
    lang: Lang,

    /// URLs shown per issue in the summary
    #[arg(long, default_value_t = 5, value_name = "N", help_heading = RESULTS)]
    examples: usize,

    /// Exit with status 1 when issues of this level (or worse) are found. With
    /// --baseline, only the new ones count
    #[arg(long, value_enum, value_name = "LEVEL", help_heading = RESULTS)]
    fail_on: Option<FailOn>,

    /// Do not show progress while crawling
    #[arg(short, long, help_heading = RESULTS)]
    quiet: bool,

    /// Settings file with limits, rules, exclusions and fields to extract
    /// [default: crawlroad.toml in the current folder, if there is one]
    #[arg(long, value_name = "FILE")]
    config: Option<PathBuf>,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Say what a rule means, why it matters and how to fix it
    Explain {
        /// Code of the rule, e.g. broken-page. Without it, list every rule
        rule: Option<String>,

        /// Language of the explanation
        #[arg(long, value_parser = lang_parser(), default_value = "en", value_name = "LANG")]
        lang: Lang,
    },

    /// Compare two crawls of the same site and say what has changed
    Diff {
        /// The first crawl: its crawl.json, or the folder of --output that has it
        previous: PathBuf,

        /// The second crawl, in the same way
        current: PathBuf,

        /// Write changes.html and changes.csv to this folder
        #[arg(short, long, value_name = "DIR")]
        output: Option<PathBuf>,

        /// Language of changes.html and of the summary. changes.csv does not
        /// change
        #[arg(long, value_parser = lang_parser(), default_value = "en", value_name = "LANG")]
        lang: Lang,

        /// Exit with status 1 when there are new issues of this level (or worse)
        #[arg(long, value_enum, value_name = "LEVEL")]
        fail_on: Option<FailOn>,
    },

    /// Open the application in the browser of this computer
    Ui {
        /// Port of this computer to use. By default 7623, or any other if it is
        /// taken
        #[arg(long, value_name = "PORT", value_parser = clap::value_parser!(u16).range(1..))]
        port: Option<u16>,

        /// Folder for the crawls. By default Crawlroad, in the one of the user
        #[arg(long, value_name = "DIR")]
        folder: Option<PathBuf>,

        /// Print the address instead of opening the browser
        #[arg(long)]
        no_browser: bool,

        /// Where to say that this program is open, for the next one to know it
        #[arg(long, value_name = "DIR", hide = true)]
        state: Option<PathBuf>,
    },
}

fn lang_parser() -> impl TypedValueParser<Value = Lang> {
    PossibleValuesParser::new(Lang::ALL.iter().map(|lang| lang.code()))
        .map(|code| Lang::from_code(&code).expect("only the codes of Lang::ALL are accepted"))
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum FailOn {
    Error,
    Warning,
    Notice,
}

impl FailOn {
    fn threshold(self) -> Severity {
        match self {
            FailOn::Error => Severity::Error,
            FailOn::Warning => Severity::Warning,
            FailOn::Notice => Severity::Notice,
        }
    }
}

/// One line that keeps rewriting itself while the crawl runs.
fn progress_line(progress: &Progress, lang: Lang) -> String {
    const WIDTH: usize = 78;
    let status = match (progress.page.status, progress.page.blocked_by_robots) {
        (Some(status), _) => status.to_string(),
        (None, true) => "blk".into(),
        (None, false) => "err".into(),
    };
    let head = format!(
        "{}  {status} ",
        report::progress(progress.done, progress.queued, lang)
    );
    let room = WIDTH.saturating_sub(head.chars().count());
    let url: String = progress.page.url.chars().take(room).collect();
    format!("\r{:<WIDTH$}", format!("{head}{url}"))
}

fn explain(rule: Option<&str>, lang: Lang) -> Result<ExitCode> {
    let Some(code) = rule else {
        report::print_rules(lang);
        return Ok(ExitCode::SUCCESS);
    };
    let Some(rule) = checks::rule_for(code) else {
        let hint = did_you_mean(code, RULES.iter().map(|rule| rule.code));
        bail!(
            "there is no rule called '{code}'.{hint}\n\
             Run '{NAME} explain' to see every rule."
        );
    };
    report::print_explanation(rule, lang);
    Ok(ExitCode::SUCCESS)
}

/// URLs shown of each thing by `crawlroad diff`.
const DIFF_EXAMPLES: usize = 5;

fn compare(
    previous: &Path,
    current: &Path,
    output: Option<&Path>,
    lang: Lang,
    fail_on: Option<FailOn>,
) -> Result<ExitCode> {
    // One after the other: the links of the first are let go before the second.
    let previous = Side::new(saved::read(previous)?);
    let current = Side::new(saved::read(current)?);
    let diff = diff::compare(&previous, &current)?;
    changes::print(&diff, DIFF_EXAMPLES, lang);
    if let Some(dir) = output {
        changes::write_files(dir, &diff, lang)?;
    }
    changes::print_output(output, lang);
    Ok(exit_code(
        fail_on.is_some_and(|level| is_worse(&diff, level)),
    ))
}

/// Whether there are new problems of `level`, or worse. The ones that cannot be
/// compared are not.
fn is_worse(diff: &Diff, level: FailOn) -> bool {
    diff.worst_new()
        .is_some_and(|severity| severity <= level.threshold())
}

fn exit_code(failed: bool) -> ExitCode {
    ExitCode::from(u8::from(failed))
}

/// The crawl of `--baseline`, if it can be compared with one of `seed`.
fn read_baseline(path: &Path, seed: &Url) -> Result<Side<'static>> {
    let baseline = Side::new(saved::read(path)?);
    diff::check_same_site(&baseline.crawl().seed, seed.as_str())
        .with_context(|| format!("--baseline {} cannot be used", path.display()))?;
    Ok(baseline)
}

/// Whether the crawl at `path` is the one that `--output` replaces.
fn is_in(path: &Path, output: &Path) -> bool {
    let file = if path.is_dir() {
        saved::file_in(path)
    } else {
        path.to_path_buf()
    };
    let place = |path: &Path| fs::canonicalize(path).ok();
    place(&file).is_some_and(|file| place(&saved::file_in(output)) == Some(file))
}

async fn run(cli: Cli) -> Result<ExitCode> {
    match &cli.command {
        Some(Command::Explain { rule, lang }) => return explain(rule.as_deref(), *lang),
        Some(Command::Diff {
            previous,
            current,
            output,
            lang,
            fail_on,
        }) => return compare(previous, current, output.as_deref(), *lang, *fail_on),
        Some(Command::Ui {
            port,
            folder,
            no_browser,
            state,
        }) => return ui(*port, folder.as_deref(), state.as_deref(), !no_browser).await,
        None => {}
    }
    let url = cli.url.as_deref().context("the URL is missing")?;
    let mut cfg = Config::new(urls::parse_start(url)?);
    // First the settings file: what the command line says goes on top.
    if let Some(file) = ConfigFile::load(cli.config.as_deref())? {
        file.apply(&mut cfg);
    }
    cfg.concurrency = cli.concurrency.max(1);
    cfg.delay = Duration::from_millis(cli.delay);
    cfg.max_pages = cli.max_pages;
    cfg.max_depth = cli.max_depth;
    cfg.timeout = Duration::from_secs(cli.timeout.max(1));
    if let Some(user_agent) = cli.user_agent {
        cfg.user_agent = user_agent;
    }
    cfg.respect_robots = !cli.ignore_robots;
    cfg.use_sitemaps = !cli.no_sitemap;
    cfg.check_external = cli.check_external;
    cfg.check_resources = !cli.no_resources;
    cfg.include_subdomains = cli.include_subdomains;
    cfg.include = cli.include;
    if !cli.exclude.is_empty() {
        cfg.exclude = cli.exclude;
    }
    cfg.headers = OwnHeaders::read(&cli.header)?;
    if cfg.headers.has_authorization() && cfg.has_credentials() {
        bail!(
            "the URL has a user name or a password, and --header has an Authorization: only one \
             of them can be sent"
        );
    }
    if let Some(path) = &cli.list {
        cfg.mode = Mode::List;
        cfg.list = list::read(path, &cfg.seed, cfg.include_subdomains)?;
        // The list says what to crawl, whatever the settings file leaves out.
        cfg.exclude.clear();
    } else if cli.sitemap_only {
        cfg.mode = Mode::Sitemap;
    }
    if let Some(path) = &cli.save_sitemap {
        report::check_sitemap_path(path)?;
    }
    // Now, and not at the end: it can be in the folder that is written to, and
    // a crawl takes too long to find out then that there is nothing to compare.
    let baseline = match &cli.baseline {
        Some(path) => Some(read_baseline(path, &cfg.seed)?),
        None => None,
    };

    let show_progress = !cli.quiet && std::io::stderr().is_terminal();
    let stop = async {
        // If the signal handler cannot be installed, never stop early.
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };
    let crawl = crawler::crawl(cfg, stop, |progress| {
        if show_progress {
            let mut err = std::io::stderr().lock();
            let _ = err.write_all(progress_line(&progress, cli.lang).as_bytes());
            let _ = err.flush();
        }
    })
    .await?;
    if show_progress {
        eprint!("\r{:<78}\r", "");
    }

    let issues = checks::analyze(&crawl);
    report::print_summary(&crawl, &issues, cli.examples, cli.lang);
    let current = Side::new(Saved::new(&crawl, &issues));
    let diff = match &baseline {
        Some(baseline) => Some(diff::compare(baseline, &current)?),
        None => None,
    };
    if let Some(diff) = &diff {
        changes::print(diff, cli.examples, cli.lang);
    }
    // Half a crawl does not take the place of the whole one it is compared with.
    let kept = cli.output.as_deref().filter(|dir| {
        let baseline = cli.baseline.as_deref();
        crawl.interrupted && baseline.is_some_and(|path| is_in(path, dir))
    });
    if let Some(dir) = kept {
        changes::print_kept(dir, cli.lang);
    } else {
        if let Some(dir) = &cli.output {
            report::write_files(dir, &crawl, &issues, diff.as_ref(), cli.lang)?;
        }
        report::print_output(cli.output.as_deref(), &crawl, cli.lang);
        if diff.is_some() {
            changes::print_output(cli.output.as_deref(), cli.lang);
        }
    }
    if let Some(path) = &cli.save_sitemap {
        report::save_sitemap(path, &crawl, cli.lang)?;
    }

    let failed = cli.fail_on.is_some_and(|level| match &diff {
        Some(diff) => is_worse(diff, level),
        None => issues
            .iter()
            .any(|issue| issue.severity <= level.threshold()),
    });
    Ok(exit_code(failed))
}

/// Serve the application until it is closed, from the page or with Ctrl+C.
async fn ui(
    port: Option<u16>,
    folder: Option<&Path>,
    state: Option<&Path>,
    open: bool,
) -> Result<ExitCode> {
    let folder = folder.map(Path::to_path_buf).or_else(Kept::default_folder);
    let folder = folder.context("the folder of the user is not known: say one with --folder")?;
    let folder = std::path::absolute(folder)?;
    let state = state.map(Path::to_path_buf).or_else(server::default_state);
    let options = server::Options {
        kept: Kept::new(&folder),
        port,
        state: state.context("the folder of the user is not known")?,
        pace: server::Pace::default(),
        open_folder: server::open_folder,
    };
    // The address has a ticket in it: it is only shown if somebody has to open
    // it by hand.
    let show = |address: &str| {
        if !open || server::open_browser(address).is_err() {
            println!("Open this address in your browser. It works once:\n  {address}");
        }
    };
    let server = match server::start(options).await? {
        Started::Here(server) => server,
        Started::Elsewhere(address) => {
            println!("{BRAND} was already open with {}.", folder.display());
            show(&address);
            return Ok(ExitCode::SUCCESS);
        }
    };
    println!("{BRAND} is open at {}", server.address());
    println!("The crawls are kept in {}", folder.display());
    println!("To close it: in the page, or with Ctrl+C here.");
    show(&server.new_page());

    let closer = server.closer();
    tokio::spawn(async move {
        asked_to_end().await;
        if closer.is_crawling() {
            // If the window was closed there is nowhere to write it.
            let _ = writeln!(
                std::io::stderr(),
                "Stopping the crawl to keep it. Again to lose it."
            );
        }
        closer.close();
        asked_to_end().await;
        std::process::exit(130);
    });
    server.run().await;
    Ok(ExitCode::SUCCESS)
}

/// Ctrl+C, the window of the terminal being closed, or what a Unix system says
/// to a program to end.
async fn asked_to_end() {
    let interrupted = async {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };
    tokio::select! {
        () = interrupted => {}
        () = told_to_end() => {}
    }
}

#[cfg(unix)]
async fn told_to_end() {
    use tokio::signal::unix::{SignalKind, signal};
    async fn told(kind: SignalKind) {
        match signal(kind) {
            Ok(mut signal) => _ = signal.recv().await,
            Err(_) => std::future::pending().await,
        }
    }
    // With `nohup` a program goes on when the window is closed. There what it
    // writes does not go to a window, and it is left as it is.
    if std::io::stdout().is_terminal() {
        tokio::select! {
            () = told(SignalKind::terminate()) => {}
            () = told(SignalKind::hangup()) => {}
        }
    } else {
        told(SignalKind::terminate()).await;
    }
}

#[cfg(windows)]
async fn told_to_end() {
    // Windows waits a few seconds for the program before it ends it.
    match tokio::signal::windows::ctrl_close() {
        Ok(mut closed) => _ = closed.recv().await,
        Err(_) => std::future::pending().await,
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    match run(Cli::parse()).await {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{NAME}: {error:#}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_definition_is_consistent() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    #[test]
    fn explain_does_not_get_in_the_way_of_a_crawl() {
        let parse = |args: &str| Cli::try_parse_from(format!("{NAME} {args}").split(' '));

        let cli = parse("example.com --output explain --include explain -q").unwrap();
        assert!(cli.command.is_none());
        assert_eq!(cli.url.as_deref(), Some("example.com"));
        assert_eq!(cli.output, Some(PathBuf::from("explain")));

        // A host called "help" or "explain" can still be crawled.
        assert_eq!(parse("help").unwrap().url.as_deref(), Some("help"));
        for args in ["https://explain", "-- explain"] {
            let cli = parse(args).unwrap();
            assert!(cli.command.is_none(), "{args}");
        }

        // One thing or the other.
        for args in ["--quiet", "example.com explain", "--quiet explain noindex"] {
            assert!(parse(args).is_err(), "{args}");
        }
    }

    #[test]
    fn what_does_not_go_together_is_told() {
        let error = |args: &str| {
            let args = format!("{NAME} example.com {args}");
            Cli::try_parse_from(args.split(' '))
                .unwrap_err()
                .to_string()
        };
        for (mode, others) in [
            (
                "--list a.txt",
                &[
                    "--sitemap-only",
                    "--max-depth 2",
                    "--include x",
                    "--exclude x",
                    "--check-external",
                    "--save-sitemap a.xml",
                ][..],
            ),
            (
                "--sitemap-only",
                &[
                    "--max-depth 2",
                    "--no-sitemap",
                    "--check-external",
                    "--save-sitemap a.xml",
                ],
            ),
            ("--save-sitemap a.xml", &["--max-depth 2"]),
        ] {
            for other in others {
                let error = error(&format!("{mode} {other}"));
                assert!(error.contains("cannot be used with"), "{error}");
                for option in [mode, other] {
                    assert!(error.contains(option.split(' ').next().unwrap()), "{error}");
                }
            }
        }
        for args in [
            "--list - --no-sitemap --no-resources",
            "--sitemap-only --exclude x",
        ] {
            let args = format!("{NAME} example.com {args}");
            assert!(Cli::try_parse_from(args.split(' ')).is_ok(), "{args}");
        }
    }

    #[test]
    fn the_language_is_english_unless_asked() {
        let lang = |args: &str| {
            let cli = Cli::try_parse_from(format!("{NAME} {args}").split(' ')).ok()?;
            Some(match cli.command {
                Some(Command::Explain { lang, .. } | Command::Diff { lang, .. }) => lang,
                Some(Command::Ui { .. }) => return None,
                None => cli.lang,
            })
        };
        assert_eq!(lang("example.com"), Some(Lang::En));
        assert_eq!(lang("example.com --lang es"), Some(Lang::Es));
        assert_eq!(lang("explain noindex"), Some(Lang::En));
        assert_eq!(lang("explain noindex --lang es"), Some(Lang::Es));
        assert_eq!(lang("explain --lang es"), Some(Lang::Es));
        assert_eq!(lang("example.com --lang fr"), None);
    }
}
