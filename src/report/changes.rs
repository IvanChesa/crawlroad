//! What changed between two crawls: the summary on screen, `changes.html` and
//! `changes.csv`.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use anyhow::{Context, Result};

use super::{BOLD, DIM, SEVERITIES, flag, opt, screen, severity_style};
use crate::BRAND;
use crate::checks::{Issue, rule_for};
use crate::diff::{Diff, Doubt, Fate, Field, Outcome, Pair, Side, Step, Which};
use crate::explanations::{Lang, title_for};
use crate::model::Page;
use crate::whole_file::Batch;

mod html;
mod words;

use words::Words;

pub use html::{write as write_page, write_data};

/// The names of the files in the folder of `--output`.
pub const PAGE: &str = "changes.html";
pub const TABLE: &str = "changes.csv";

/// Write `changes.html` (in `lang`) and `changes.csv` to `dir`. The second one
/// is data: it is the same whatever the language.
pub fn write_files(dir: &Path, diff: &Diff, lang: Lang) -> Result<()> {
    fs::create_dir_all(dir).with_context(|| format!("could not create {}", dir.display()))?;
    let mut files = Batch::default();
    add_files(&mut files, dir, diff, lang)?;
    files.finish()
}

pub(super) fn add_files(files: &mut Batch, dir: &Path, diff: &Diff, lang: Lang) -> Result<()> {
    files.write(&dir.join(PAGE), |out| Ok(write_page(out, diff, lang)?))?;
    files.write(&dir.join(TABLE), |out| write_table(out, diff))
}

/// The answer in one sentence: "Worse than before."
pub fn verdict(diff: &Diff, lang: Lang) -> String {
    Words(lang).verdict(diff)
}

/// Print what has changed. Up to `examples` URLs are shown of each thing.
pub fn print(diff: &Diff, examples: usize, lang: Lang) {
    let mut out = anstream::stdout().lock();
    // A closed pipe is not worth a panic.
    let _ = write_summary(&mut out, diff, examples, lang);
}

/// Say that the folder keeps the crawl it had, because the new one was stopped.
pub fn print_kept(dir: &Path, lang: Lang) {
    let dir = dir.display();
    let text = match lang {
        Lang::En => format!(
            "The crawl was stopped, so nothing was written to {dir}: it still has the crawl to \
             compare with."
        ),
        Lang::Es => format!(
            "El rastreo se detuvo, así que no se ha escrito nada en {dir}: conserva el rastreo \
             con el que comparar."
        ),
    };
    let _ = writeln!(anstream::stdout().lock(), "{text}");
}

/// Print where the files are or, without a folder, how to get them.
pub fn print_output(dir: Option<&Path>, lang: Lang) {
    let text = match (dir.map(Path::display), lang) {
        (Some(dir), Lang::En) => {
            format!("What has changed, in {dir}: open {PAGE} ({TABLE} has the data)")
        }
        (Some(dir), Lang::Es) => {
            format!("Lo que ha cambiado, en {dir}: abre {PAGE} (los datos están en {TABLE})")
        }
        (None, Lang::En) => "Add --output DIR to save the changes as HTML and CSV.".into(),
        (None, Lang::Es) => "Añade --output CARPETA para guardar los cambios en HTML y CSV.".into(),
    };
    let _ = writeln!(anstream::stdout().lock(), "{text}");
}

/// The title of a rule. One of a later version is told by its code.
fn title(issue: &Issue, now: &Side, lang: Lang) -> String {
    rule_for(&issue.code).map_or_else(
        || issue.code.to_string(),
        |rule| title_for(rule, lang, &now.crawl().settings.limits).into_owned(),
    )
}

/// The reasons that are told together.
const DOUBTS: [Doubt; 6] = [
    Doubt::Rule,
    Doubt::Revision,
    Doubt::Unseen(crate::diff::Unseen::Cut),
    Doubt::Limit,
    Doubt::OtherRule,
    Doubt::Partial,
];

fn is_same_kind(a: Doubt, b: Doubt) -> bool {
    a == b || matches!((a, b), (Doubt::Unseen(_), Doubt::Unseen(_)))
}

/// Whether the second crawl looked everywhere there was to look.
fn looked_everywhere(now: &Side) -> bool {
    let settings = &now.crawl().settings;
    settings.mode.follows_links()
        && settings.max_depth.is_none()
        && settings.include.is_empty()
        && settings.exclude.is_empty()
        && settings.use_sitemaps
}

// ---------------------------------------------------------------- the screen

fn write_summary(out: &mut impl Write, diff: &Diff, examples: usize, lang: Lang) -> io::Result<()> {
    let words = Words(lang);
    let of = |english: &'static str, spanish: &'static str| match lang {
        Lang::En => english,
        Lang::Es => spanish,
    };
    writeln!(
        out,
        "\n{BOLD}{BRAND} {}{BOLD:#}  {} {}\n",
        env!("CARGO_PKG_VERSION"),
        of("What has changed on", "Qué ha cambiado en"),
        diff.now.crawl().seed
    )?;
    for (label, side) in [
        (of("First crawl", "Primer rastreo"), diff.was),
        (of("Second crawl", "Segundo rastreo"), diff.now),
    ] {
        let crawl = side.crawl();
        let inside = crawl.pages.iter().filter(|page| page.internal).count();
        // "2026-12-27T17:18:30+01:00", which is what tells two of them apart.
        let started = crawl.started.replacen('T', " ", 1);
        writeln!(out, "  {label:<20}{started}, {}", words.urls(inside))?;
    }
    writeln!(out, "\n{BOLD}{}{BOLD:#}", words.verdict(diff))?;
    for line in super::wrap(&words.facts(diff), 78) {
        writeln!(out, "{line}")?;
    }

    let differences = words.differences(diff);
    if !differences.is_empty() {
        writeln!(out, "\n{BOLD}{}{BOLD:#}", words.apart(diff))?;
        for told in differences {
            let text = format!("{} {}", told.what, told.so);
            for (i, line) in super::wrap(text.trim_end(), 74).iter().enumerate() {
                writeln!(out, "  {} {line}", if i == 0 { "-" } else { " " })?;
            }
        }
    }

    let (start, end) = (diff.counts.start, diff.counts.end);
    let heading = of("Pages that can be indexed", "Páginas que se pueden indexar");
    writeln!(
        out,
        "\n{BOLD}{heading}: {} → {}{BOLD:#}",
        words.number(start),
        words.number(end)
    )?;
    let more = |out: &mut dyn Write, shown: usize, total: usize| {
        if total > shown && shown > 0 {
            let more = screen::and_more(total - shown, lang);
            writeln!(out, "        {DIM}… {more}{DIM:#}")?;
        }
        io::Result::Ok(())
    };
    for step in Step::ALL {
        let pairs: Vec<&Pair> = diff.having(Fate::Step(step)).collect();
        if pairs.is_empty() {
            continue;
        }
        let sign = if step.is_entry() { "+" } else { "−" };
        let count = format!("{sign}{}", words.number(pairs.len()));
        writeln!(
            out,
            "  {BOLD}{count:>5}{BOLD:#}  {}",
            words.step(step, pairs.len())
        )?;
        for pair in pairs.iter().take(examples) {
            writeln!(out, "         {}", pair.url)?;
        }
        more(out, examples, pairs.len())?;
    }

    let list = |out: &mut dyn Write, problems: &[&Issue], examples: usize| {
        let mut rest = problems;
        while let Some(first) = rest.first() {
            let same = rest.iter().take_while(|issue| issue.code == first.code);
            let (group, after) = rest.split_at(same.count());
            rest = after;
            let style = severity_style(first.severity);
            writeln!(
                out,
                "  {style}{:>5}{style:#}  {}  {DIM}{}{DIM:#}",
                words.number(group.len()),
                title(first, diff.now, lang),
                first.code
            )?;
            for issue in group.iter().take(examples) {
                let detail = issue.data.phrase(lang);
                match detail.as_str() {
                    "" => writeln!(out, "         {}", issue.url)?,
                    _ => writeln!(out, "         {}  {DIM}{detail}{DIM:#}", issue.url)?,
                }
            }
            more(out, examples, group.len())?;
        }
        io::Result::Ok(())
    };
    let found = |outcome| -> Vec<&Issue> { diff.with(outcome).map(|p| p.issue).collect() };
    let perhaps = |issues: &[&Issue]| {
        let kinds = SEVERITIES.map(|severity| {
            let n = issues.iter().filter(|i| i.severity == severity).count();
            (n > 0).then(|| words.severity(n, severity))
        });
        kinds.into_iter().flatten().collect::<Vec<_>>().join(", ")
    };

    let new = found(Outcome::New);
    let heading = of("New problems", "Problemas nuevos");
    if new.is_empty() {
        writeln!(out, "\n{BOLD}{heading}: {}{BOLD:#}", of("none", "ninguno"))?;
    } else {
        writeln!(out, "\n{BOLD}{heading}: {}{BOLD:#}", perhaps(&new))?;
        list(out, &new, examples)?;
    }
    let solved = found(Outcome::Solved);
    if !solved.is_empty() {
        let heading = of("Solved", "Resueltos");
        writeln!(out, "\n{BOLD}{heading}: {}{BOLD:#}", perhaps(&solved))?;
        list(out, &solved, 0)?;
    }

    let unsure: Vec<(Doubt, &Issue)> = diff
        .problems
        .iter()
        .filter_map(|problem| match problem.outcome {
            Outcome::NotCompared(doubt, _) => Some((doubt, problem.issue)),
            _ => None,
        })
        .collect();
    if !unsure.is_empty() {
        let all: Vec<&Issue> = unsure.iter().map(|(_, issue)| *issue).collect();
        let heading = of(
            "Cannot be compared, neither new nor solved",
            "No se pueden comparar, ni nuevos ni resueltos",
        );
        writeln!(out, "\n{BOLD}{heading}: {}{BOLD:#}", perhaps(&all))?;
        for doubt in DOUBTS {
            let same = unsure.iter().filter(|(d, _)| is_same_kind(*d, doubt));
            let n = same.count();
            if n > 0 {
                writeln!(out, "  {:>5}  {}", words.number(n), words.doubt(doubt)[0])?;
            }
        }
    }

    writeln!(out)?;
    let left = found(Outcome::LeftWithPage);
    let still = found(Outcome::Still);
    for (issues, english, spanish) in [
        (
            &left,
            "Went away with their page",
            "Desaparecieron con su página",
        ),
        (&still, "Still there", "Siguen ahí"),
    ] {
        if !issues.is_empty() {
            writeln!(out, "{}: {}", of(english, spanish), perhaps(issues))?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- the table

/// One row for each thing that changed: the names in it are a public interface.
/// Write `changes.csv` to `out`.
pub fn write_table(out: &mut impl Write, diff: &Diff) -> Result<()> {
    let mut csv = csv::Writer::from_writer(out);
    csv.write_record([
        "change",
        "url",
        "field",
        "previous",
        "current",
        "severity",
        "code",
        "detail",
        "not_compared_because",
    ])?;
    for pair in diff.pairs.iter().filter(|pair| !pair.is_same()) {
        let why = pair.unseen.map_or("", |(_, why)| why.code());
        let change = match (pair.unseen, pair.was, pair.now) {
            (Some(_), ..) => "url_not_compared",
            (None, None, _) => "url_new",
            (None, _, None) => "url_gone",
            (None, Some(_), Some(_)) => "url_changed",
        };
        for (field, was, now) in cells(pair) {
            csv.write_record([change, pair.url, field, &was, &now, "", "", "", why])?;
        }
    }
    for problem in &diff.problems {
        let (change, why) = match problem.outcome {
            Outcome::New => ("problem_new", ""),
            Outcome::Solved => ("problem_solved", ""),
            Outcome::LeftWithPage => ("problem_gone_with_page", ""),
            Outcome::NotCompared(doubt, _) => ("problem_not_compared", doubt.code()),
            Outcome::Still => continue,
        };
        // The crawl that has it: `previous` or `current`.
        let (was, now) = match problem.outcome {
            Outcome::New | Outcome::NotCompared(_, Which::Second) => ("no", "yes"),
            _ => ("yes", "no"),
        };
        let issue = problem.issue;
        csv.write_record([
            change,
            &issue.url,
            "",
            was,
            now,
            issue.severity.as_str(),
            &issue.code,
            &issue.data.phrase(Lang::En),
            why,
        ])?;
    }
    Ok(csv.flush()?)
}

/// The fields of a URL that changed, with the names and the values that they
/// have in `pages.csv`. If only one of the crawls has the URL, what it is.
fn cells(pair: &Pair) -> Vec<(&'static str, String, String)> {
    type Read = fn(&Page) -> String;
    const STATUS: (&str, Read) = ("status", |page| opt(&page.status));
    const INDEXABLE: (&str, Read) = ("indexable", |page| match page.internal {
        true => flag(page.indexability().0),
        false => String::new(),
    });
    let mut fields: Vec<(&str, Read)> = Vec::new();
    match (pair.was, pair.now) {
        (Some(was), Some(now)) => {
            for field in &pair.changed {
                match field {
                    Field::Answer => fields.extend::<[(&str, Read); 3]>([
                        STATUS,
                        ("error", |page| opt(&page.error)),
                        ("blocked_by_robots", |page| flag(page.blocked_by_robots)),
                    ]),
                    Field::Redirect => {
                        fields.push(("redirect_to", |page| opt(&page.redirect_to)));
                    }
                    Field::Indexing => fields.extend::<[(&str, Read); 3]>([
                        INDEXABLE,
                        ("not_indexable_because", |page| {
                            page.indexability().1.to_string()
                        }),
                        // A page that is now a file, for example.
                        ("content_type", |page| opt(&page.content_type)),
                    ]),
                    Field::Canonical => fields.push(("canonical", |page| {
                        page.canonical().unwrap_or_default().to_string()
                    })),
                    Field::Title => fields.push(("title", |page| {
                        page.html.as_ref().map_or(String::new(), |h| opt(&h.title))
                    })),
                    Field::Description => fields.push(("description", |page| {
                        let html = page.html.as_ref();
                        html.map_or(String::new(), |h| opt(&h.description))
                    })),
                    Field::Heading => fields.push(("h1", |page| {
                        let html = page.html.as_ref();
                        html.map_or(String::new(), |h| h.h1.join(" | "))
                    })),
                }
            }
            // A page that cannot be compared can have nothing else to show.
            if fields.is_empty() {
                fields.push(INDEXABLE);
            }
            let all = fields
                .iter()
                .map(|(name, read)| (*name, read(was), read(now)));
            let mut differ: Vec<_> = all.clone().filter(|(_, was, now)| was != now).collect();
            if differ.is_empty() {
                differ = all.take(1).collect();
            }
            differ
        }
        (was, now) => {
            let read = |page: Option<&Page>, read: Read| page.map(read).unwrap_or_default();
            [STATUS, INDEXABLE]
                .into_iter()
                .map(|(name, of)| (name, read(was, of), read(now, of)))
                .filter(|(name, was, now)| *name == "status" || !(was.is_empty() && now.is_empty()))
                .collect()
        }
    }
}

/// How many problems of each severity each crawl found.
fn found_in(diff: &Diff) -> [[usize; 3]; 2] {
    let mut found = [[0; 3]; 2];
    for problem in &diff.problems {
        let sides = match problem.outcome {
            Outcome::Still => &[0, 1][..],
            Outcome::New | Outcome::NotCompared(_, Which::Second) => &[1],
            _ => &[0],
        };
        for side in sides {
            found[*side][problem.issue.severity as usize] += 1;
        }
    }
    found
}
