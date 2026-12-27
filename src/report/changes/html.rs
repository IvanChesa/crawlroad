//! `changes.html`: what changed between two crawls, as one page that opens
//! offline. It shares its look, and most of what it can do, with the report of
//! a crawl: see [`super::super::page`].

use std::borrow::Cow;
use std::collections::HashMap;
use std::io::{self, Write};

use serde::Serialize;

use super::super::page::{self, CSS, Piece, clip, clipped, is_false, is_zero, pieces};
use super::words::Words;
use super::{DOUBTS, found_in, is_same_kind, looked_everywhere, title};
use crate::checks::{Issue, rule_for};
use crate::detail::failure;
use crate::diff::{
    Counts, Diff, Difference, Doubt, Fate, Field, Outcome, Pair, Problem, Side, Step, Unseen,
    Verdict, Which,
};
use crate::explanations::{Lang, explanation_for};
use crate::model::Page;
use crate::{BRAND, NAME};

const PAGE: &str = include_str!("../assets/changes.html");
const OWN_CSS: &str = include_str!("../assets/changes.css");
const SCRIPT: &str = include_str!("../assets/changes.js");

/// Version of the shape of the embedded data.
const DATA_VERSION: u32 = 1;
/// Problems listed of each rule, when both crawls found them. The report of the
/// second one has them all.
const STILL_MAX: usize = 50;

/// The words of the page in one language.
fn words(lang: Lang) -> &'static str {
    match lang {
        Lang::En => include_str!("../assets/changes.en.js"),
        Lang::Es => include_str!("../assets/changes.es.js"),
    }
}

/// Write what `diff` says to `out`.
pub fn write(out: &mut impl Write, diff: &Diff, lang: Lang) -> io::Result<()> {
    page::fill(out, PAGE, lang, |marker, out| match marker {
        "css" => out.write_all(CSS.as_bytes()),
        "own_css" => out.write_all(OWN_CSS.as_bytes()),
        "text" => out.write_all(words(lang).as_bytes()),
        "script" => out.write_all(SCRIPT.as_bytes()),
        "data" => page::write_data(out, &Data::new(diff, lang)),
        _ => unreachable!("unknown marker {marker}"),
    })
}

// ---------------------------------------------------------------- the data
//
// As in the report of a crawl, the keys are short and what says nothing is left
// out. A URL is named by its position in `urls`, where there are only the ones
// that changed or that have a problem to tell.

#[derive(Serialize)]
struct Data<'a> {
    v: u32,
    tool: &'static str,
    /// The version that compares.
    version: &'static str,
    seed: &'a str,
    was: SideRow<'a>,
    now: SideRow<'a>,
    /// `same`, `calm`, `better`, `mixed` or `worse`, and how it is said.
    verdict: &'static str,
    says: String,
    facts: String,
    /// How the crawls differ, and the heading of that.
    apart: &'static str,
    differs: Vec<DifferenceRow>,
    counts: CountRow,
    steps: Vec<StepRow>,
    /// Pages that can still be indexed, with something changed.
    changed: Vec<usize>,
    /// The other URLs that changed.
    beside: Vec<usize>,
    urls: Vec<UrlRow<'a>>,
    /// Code, severity, title and, if this version knows it, what it means, why
    /// it matters and how to fix it.
    rules: Vec<Vec<Cow<'static, str>>>,
    problems: Problems<'a>,
    doubts: Vec<DoubtRow>,
    /// The command that makes this page.
    again: String,
}

#[derive(Serialize)]
struct SideRow<'a> {
    version: &'a str,
    started: &'a str,
    /// Seconds.
    duration: f64,
    command: String,
    #[serde(skip_serializing_if = "is_false")]
    cut: bool,
    /// The limit of URLs that cut it.
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<usize>,
    urls: usize,
    external: usize,
    pages: usize,
    sitemap: usize,
    checks: usize,
    /// Problems of each severity.
    found: [usize; 3],
}

#[derive(Serialize)]
struct DifferenceRow {
    /// Which row of the table of the two crawls it is about.
    k: &'static str,
    what: String,
    so: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    row: Option<[String; 3]>,
}

#[derive(Serialize)]
struct CountRow {
    start: usize,
    end: usize,
    /// Pages that can be indexed in which nothing changed.
    straight: usize,
    compared: usize,
    /// URLs of any kind in which nothing changed.
    same: usize,
}

#[derive(Serialize)]
struct StepRow {
    k: &'static str,
    t: String,
    why: &'static str,
    list: Vec<usize>,
}

#[derive(Serialize)]
struct UrlRow<'a> {
    u: &'a str,
    /// It is on another site.
    #[serde(skip_serializing_if = "is_false")]
    x: bool,
    /// It is not one that a crawl asked for.
    #[serde(skip_serializing_if = "is_false")]
    o: bool,
    /// What happened to it. Nothing, if it is not here.
    #[serde(skip_serializing_if = "Option::is_none")]
    k: Option<&'static str>,
    /// 1 if a crawl did not get to it, 2 if it did not check it.
    #[serde(skip_serializing_if = "Option::is_none")]
    un: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    was: Option<PageRow<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    now: Option<PageRow<'a>>,
    /// The fields that changed.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    ch: Vec<&'static str>,
}

/// A URL in one of the crawls.
#[derive(Serialize)]
struct PageRow<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    s: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    e: Option<Cow<'a, str>>,
    /// Blocked by robots.txt.
    #[serde(skip_serializing_if = "is_false")]
    rb: bool,
    /// It was read as a web page.
    #[serde(skip_serializing_if = "is_false")]
    pg: bool,
    /// Where it redirects.
    #[serde(skip_serializing_if = "Option::is_none")]
    r: Option<&'a str>,
    /// Indexable, and the reason when it is not.
    #[serde(skip_serializing_if = "is_false")]
    ix: bool,
    #[serde(skip_serializing_if = "str::is_empty")]
    why: &'static str,
    /// Canonical, or 1 when it is the page itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    c: Option<Canonical<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    t: Option<Cow<'a, str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ds: Option<Cow<'a, str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    h1: Option<Cow<'a, str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lang: Option<Cow<'a, str>>,
    /// Clicks from the start.
    #[serde(skip_serializing_if = "Option::is_none")]
    d: Option<u32>,
    /// Pages that link to it.
    #[serde(skip_serializing_if = "is_zero")]
    n: usize,
    /// Words.
    #[serde(skip_serializing_if = "Option::is_none")]
    w: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ms: Option<u64>,
    /// In the sitemap.
    #[serde(skip_serializing_if = "is_false")]
    sm: bool,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Canonical<'a> {
    Itself(u8),
    Url(&'a str),
}

/// Rule, URL and detail.
#[derive(Serialize)]
struct Found<'a>(usize, usize, Vec<Piece<'a>>);

#[derive(Serialize)]
struct Problems<'a> {
    new: Vec<Found<'a>>,
    solved: Vec<Found<'a>>,
    /// They left with their page.
    left: Vec<Found<'a>>,
    /// With its position in `doubts`, and the crawl that has it: 0 or 1.
    unsure: Vec<(Found<'a>, usize, u8)>,
    /// How many there are of each rule, and the first ones.
    still: Vec<(usize, usize, Vec<Found<'a>>)>,
}

/// Why some problems cannot be compared.
#[derive(Serialize)]
struct DoubtRow {
    t: &'static str,
    why: &'static str,
}

impl<'a> SideRow<'a> {
    fn new(side: &'a Side<'a>, found: [usize; 3], lang: Lang) -> Self {
        let crawl = side.crawl();
        let pages = crawl.pages.iter().filter(|page| page.internal);
        let (mut urls, mut html) = (0, 0);
        for page in pages {
            urls += 1;
            html += usize::from(page.html.is_some());
        }
        Self {
            version: &side.saved.version,
            started: &crawl.started,
            duration: crawl.duration.as_secs_f64(),
            command: super::super::html::command(crawl, lang),
            cut: side.is_cut(),
            limit: side.stopped_at(),
            urls,
            external: crawl.pages.len() - urls,
            pages: html,
            sitemap: crawl.sitemap_urls,
            checks: side.saved.rules.run.len(),
            found,
        }
    }
}

/// The name of a step in the script, which knows how to draw it.
fn step_key(step: Step) -> &'static str {
    match step {
        Step::Broken => "broken",
        Step::Noindex => "noindex",
        Step::Blocked => "blocked",
        Step::Canonical => "canonical",
        Step::Unreadable => "unreadable",
        Step::Refresh => "refresh",
        Step::NotAPage => "notapage",
        Step::Redirect => "redirect",
        Step::Gone => "gone",
        Step::NotReached => "away",
        Step::OutUnknown => "outunknown",
        Step::Back => "back",
        Step::Added => "added",
        Step::Appeared => "appeared",
        Step::InUnknown => "inunknown",
    }
}

fn fate_key(fate: Fate) -> Option<&'static str> {
    Some(match fate {
        Fate::Same => return None,
        Fate::Step(step) => step_key(step),
        Fate::Changed => "changed",
        Fate::OtherNew => "besideNew",
        Fate::OtherGone => "besideGone",
        Fate::OtherChanged => "besideChanged",
        Fate::OtherUnknown => "besideFar",
    })
}

fn field_key(field: Field) -> &'static str {
    match field {
        Field::Answer => "status",
        Field::Redirect => "redirect",
        Field::Indexing => "index",
        Field::Canonical => "canonical",
        Field::Title => "title",
        Field::Description => "description",
        Field::Heading => "heading",
    }
}

fn difference_key(difference: &Difference) -> &'static str {
    match difference {
        Difference::Order => "order",
        Difference::Cut { .. } => "end",
        Difference::Sitemaps { .. } => "sitemap",
        Difference::Rules { .. } => "checks",
        Difference::Revisions { .. } | Difference::Version { .. } => "version",
        Difference::Start { .. } | Difference::Limit { .. } | Difference::Setting { .. } => "own",
    }
}

fn page_row<'a>(page: &'a Page, side: &Side, lang: Lang) -> PageRow<'a> {
    let (indexable, why) = page.indexability();
    let html = page.html.as_ref();
    // One that is empty says as much as one that is not there.
    let text = |text: Option<&'a String>| text.filter(|t| !t.is_empty()).map(|t| clip(t).0);
    let headings = html.map(|html| html.h1.join(" | "));
    PageRow {
        s: page.status,
        e: page.error.as_deref().map(|error| failure(error, lang)),
        rb: page.blocked_by_robots,
        pg: html.is_some(),
        r: page.redirect_to.as_deref(),
        ix: page.internal && html.is_some() && indexable,
        why: if page.internal { why } else { "" },
        c: page.canonical().map(|url| match url == page.url {
            true => Canonical::Itself(1),
            false => Canonical::Url(url),
        }),
        t: text(html.and_then(|html| html.title.as_ref())),
        ds: text(html.and_then(|html| html.description.as_ref())),
        h1: headings
            .filter(|h1| !h1.is_empty())
            .map(|h1| Cow::Owned(clip(&h1).0.into_owned())),
        lang: html.and_then(|html| clipped(&html.lang)),
        d: page.depth,
        n: side.linked_from.get(&page.url).copied().unwrap_or(0),
        w: html.map(|html| html.word_count),
        ms: page.response_ms,
        sm: page.in_sitemap,
    }
}

/// The URLs that the page tells something of, each one once.
struct Urls<'a, 'b> {
    diff: &'b Diff<'a>,
    lang: Lang,
    pairs: HashMap<&'a str, &'b Pair<'a>>,
    index: HashMap<&'a str, usize>,
    rows: Vec<UrlRow<'a>>,
}

impl<'a> Urls<'a, '_> {
    fn at(&mut self, url: &'a str) -> usize {
        if let Some(&at) = self.index.get(url) {
            return at;
        }
        let row = match self.pairs.get(url) {
            Some(pair) => self.row(pair),
            None => UrlRow {
                u: url,
                x: false,
                o: true,
                k: None,
                un: None,
                was: None,
                now: None,
                ch: vec![],
            },
        };
        self.rows.push(row);
        self.index.insert(url, self.rows.len() - 1);
        self.rows.len() - 1
    }

    fn row(&self, pair: &Pair<'a>) -> UrlRow<'a> {
        let Diff { was, now, .. } = self.diff;
        let of = |page: Option<&'a Page>, side| page.map(|page| page_row(page, side, self.lang));
        UrlRow {
            u: pair.url,
            x: [pair.was, pair.now]
                .iter()
                .flatten()
                .all(|page| !page.internal),
            o: false,
            k: fate_key(pair.fate),
            un: pair.unseen.map(|(_, why)| match why {
                Unseen::External | Unseen::Resources => 2,
                _ => 1,
            }),
            was: of(pair.was, was),
            now: of(pair.now, now),
            ch: pair.changed.iter().map(|field| field_key(*field)).collect(),
        }
    }
}

impl<'a> Data<'a> {
    fn new(diff: &'a Diff<'a>, lang: Lang) -> Self {
        let mut urls = Urls {
            diff,
            lang,
            pairs: diff.pairs.iter().map(|pair| (pair.url, pair)).collect(),
            index: HashMap::new(),
            rows: Vec::new(),
        };
        let words = Words(lang);
        let everywhere = looked_everywhere(diff.now);

        // The URLs that changed are all here before any detail names one.
        let mut listed =
            |fate| -> Vec<usize> { diff.having(fate).map(|pair| urls.at(pair.url)).collect() };
        let steps = Step::ALL.map(|step| {
            let list = listed(Fate::Step(step));
            StepRow {
                k: step_key(step),
                t: words.step(step, list.len()),
                why: words.step_means(step, list.len(), everywhere),
                list,
            }
        });
        let changed = listed(Fate::Changed);
        let beside = [
            Fate::OtherChanged,
            Fate::OtherNew,
            Fate::OtherGone,
            Fate::OtherUnknown,
        ];
        let beside = beside.into_iter().flat_map(&mut listed).collect();

        let (rules, problems, doubts) = problems(diff, &mut urls, lang);
        let [found_was, found_now] = found_in(diff);
        let Counts {
            start,
            end,
            compared,
            same,
            ..
        } = diff.counts;
        let went = |steps: &[StepRow]| -> usize { steps.iter().map(|step| step.list.len()).sum() };
        // The ones that are out were in the first count: the rest stayed.
        let out = went(&steps[..Step::Back as usize]);
        let straight = start - out - changed.len();
        let mut again = format!("{NAME} diff previous current --output changes");
        if lang != Lang::default() {
            again.push_str(" --lang ");
            again.push_str(lang.code());
        }
        Self {
            v: DATA_VERSION,
            tool: BRAND,
            version: env!("CARGO_PKG_VERSION"),
            seed: &diff.now.crawl().seed,
            was: SideRow::new(diff.was, found_was, lang),
            now: SideRow::new(diff.now, found_now, lang),
            verdict: match diff.verdict {
                Verdict::Same => "same",
                Verdict::Calm => "calm",
                Verdict::Better => "better",
                Verdict::Mixed => "mixed",
                Verdict::Worse => "worse",
            },
            says: words.verdict(diff),
            facts: words.facts(diff),
            apart: words.apart(diff),
            differs: diff
                .differences
                .iter()
                .zip(words.differences(diff))
                .map(|(difference, told)| DifferenceRow {
                    k: difference_key(difference),
                    what: told.what,
                    so: told.so,
                    row: told.row,
                })
                .collect(),
            counts: CountRow {
                start,
                end,
                straight,
                compared,
                same,
            },
            steps: steps
                .into_iter()
                .filter(|step| !step.list.is_empty())
                .collect(),
            changed,
            beside,
            urls: urls.rows,
            rules,
            problems,
            doubts,
            again,
        }
    }
}

type RuleRows = Vec<Vec<Cow<'static, str>>>;

fn problems<'a>(
    diff: &'a Diff<'a>,
    urls: &mut Urls<'a, '_>,
    lang: Lang,
) -> (RuleRows, Problems<'a>, Vec<DoubtRow>) {
    let mut rules: RuleRows = Vec::new();
    let mut last = None;
    let mut found = Problems {
        new: vec![],
        solved: vec![],
        left: vec![],
        unsure: vec![],
        still: vec![],
    };
    // The reasons there are, in their order.
    let mut there = DOUBTS.to_vec();
    there.retain(|doubt| {
        diff.problems
            .iter()
            .any(|p| matches!(p.outcome, Outcome::NotCompared(d, _) if is_same_kind(d, *doubt)))
    });
    for Problem { issue, outcome } in &diff.problems {
        // The problems of a rule are together.
        if last != Some(&*issue.code) {
            last = Some(&*issue.code);
            rules.push(rule_row(issue, diff.now, lang));
        }
        let rule = rules.len() - 1;
        if *outcome == Outcome::Still {
            if found.still.last().is_none_or(|(last, ..)| *last != rule) {
                found.still.push((rule, 0, vec![]));
            }
            let (_, count, first) = found.still.last_mut().expect("it was just put there");
            *count += 1;
            if *count > STILL_MAX {
                continue;
            }
            let at = urls.at(&issue.url);
            first.push(Found(rule, at, pieces(&issue.data, &urls.index, lang)));
            continue;
        }
        let at = urls.at(&issue.url);
        let row = Found(rule, at, pieces(&issue.data, &urls.index, lang));
        match outcome {
            Outcome::New => found.new.push(row),
            Outcome::Solved => found.solved.push(row),
            Outcome::LeftWithPage => found.left.push(row),
            Outcome::NotCompared(doubt, which) => {
                let why = there.iter().position(|d| is_same_kind(*d, *doubt));
                let side = u8::from(*which == Which::Second);
                found.unsure.push((row, why.expect("it was kept"), side));
            }
            Outcome::Still => unreachable!("it was told above"),
        }
    }
    let doubts = there.into_iter().map(|doubt: Doubt| {
        let [t, why] = Words(lang).doubt(doubt);
        DoubtRow { t, why }
    });
    (rules, found, doubts.collect())
}

/// The texts of a rule, with the limits of the second crawl.
fn rule_row(issue: &Issue, now: &Side, lang: Lang) -> Vec<Cow<'static, str>> {
    let mut row: Vec<Cow<str>> = vec![
        issue.code.to_string().into(),
        issue.severity.as_str().into(),
        title(issue, now, lang).into(),
    ];
    if let Some(rule) = rule_for(&issue.code) {
        let texts = explanation_for(rule, lang, &now.crawl().settings.limits);
        row.extend([texts.meaning, texts.why, texts.fix]);
    }
    row
}

#[cfg(test)]
mod tests {
    use super::super::super::page::tests::{keys, no_piece_ends_its_element};
    use super::*;

    #[test]
    fn the_pieces_fit_together() {
        for &lang in Lang::ALL {
            no_piece_ends_its_element(PAGE, &[CSS, OWN_CSS], &[SCRIPT, words(lang)]);
        }
    }

    /// The name of the program comes with the data, and only from there.
    #[test]
    fn the_name_is_not_written_in_the_assets() {
        for &lang in Lang::ALL {
            for piece in [PAGE, OWN_CSS, SCRIPT, words(lang)] {
                assert!(!piece.to_lowercase().contains(NAME));
            }
        }
    }

    /// The code of a rule comes from a file that anyone can have written.
    #[test]
    fn the_code_of_a_rule_is_not_markup() {
        assert!(SCRIPT.contains("${esc(R.rules[r].code)}"));
        assert!(!SCRIPT.contains(".code}"));
    }

    /// A word that is missing in one language would be an `undefined` in the
    /// page.
    #[test]
    fn every_language_has_the_same_words() {
        let english = keys(words(Lang::En));
        for key in ["pageHtml.skip", "fate.new.none", "sheet.facts.state"] {
            assert!(english.contains(key), "{key} was not found: {english:?}");
        }
        for &lang in Lang::ALL {
            let these = keys(words(lang));
            let apart: Vec<_> = english.symmetric_difference(&these).collect();
            assert!(apart.is_empty(), "{lang:?}: {apart:?}");
            assert!(words(lang).contains(&format!("\n    lang: '{}',", lang.code())));
        }
    }

    /// Everything that can happen to a URL, and every field, has its words.
    #[test]
    fn the_page_has_a_word_for_everything() {
        let fates = Step::ALL.map(Fate::Step).into_iter().chain([
            Fate::Changed,
            Fate::OtherNew,
            Fate::OtherGone,
            Fate::OtherChanged,
            Fate::OtherUnknown,
        ]);
        let mut wanted: Vec<String> = fates
            .map(|fate| format!("change.{}", fate_key(fate).unwrap()))
            .collect();
        for field in [
            Field::Answer,
            Field::Redirect,
            Field::Indexing,
            Field::Canonical,
            Field::Title,
            Field::Description,
            Field::Heading,
        ] {
            wanted.push(format!("fields.{}", field_key(field)));
            wanted.push(format!("fieldNames.{}", field_key(field)));
        }
        let mut rest = PAGE;
        while let Some(at) = rest.find(" data-t") {
            rest = &rest[at + " data-t".len()..];
            let (kind, value) = rest.split_once("=\"").unwrap();
            let key = value.split('"').next().unwrap();
            let group = if kind.is_empty() {
                "pageHtml"
            } else {
                "pageLabels"
            };
            wanted.push(format!("{group}.{key}"));
        }
        let there = keys(words(Lang::En));
        for key in wanted {
            assert!(there.contains(&key), "{key}");
        }
    }
}
