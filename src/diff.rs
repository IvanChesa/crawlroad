//! What changed between two crawls of the same site.
//!
//! One rule goes for everything here: something is new, gone or solved only if
//! both crawls could have seen it. When one of them could not, it goes apart,
//! with the reason. And a problem is not solved because its page has gone.
//!
//! Two URLs are the same when they are written the same. Two problems, when
//! they have the same rule and the same [`Issue::key`]. What each rule needs of
//! a crawl is next to the rule, in `src/checks/`.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use anyhow::{Result, bail};
use chrono::DateTime;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::NAME;
use crate::checks::resources::Kind;
use crate::checks::{Issue, Need, RULES, Severity, indexing, redirects, resources, rule_for};
use crate::config::{Mode, Settings};
use crate::detail::Detail;
use crate::model::{CrawlResult, Page};
use crate::saved::Saved;
use crate::urls::strip_www;

/// One of the two crawls, ready to be compared.
#[derive(Debug, Clone)]
pub struct Side<'a> {
    pub saved: Saved<'a>,
    /// How many pages link to each URL that has any link.
    pub linked_from: HashMap<String, usize>,
}

impl<'a> Side<'a> {
    /// The links are most of what a crawl takes in memory, and only how many
    /// there are is needed: the ones of a crawl that was read are let go.
    pub fn new(mut saved: Saved<'a>) -> Self {
        let mut linked_from: HashMap<&str, (usize, &str)> = HashMap::new();
        // The links of a page are together.
        for edge in saved.crawl.edges.iter().filter(|e| e.from != e.to) {
            let (pages, last) = linked_from.entry(&edge.to).or_default();
            if *last != edge.from {
                (*pages, *last) = (*pages + 1, &edge.from);
            }
        }
        let linked_from = linked_from
            .into_iter()
            .map(|(url, (pages, _))| (url.to_string(), pages))
            .collect();
        if let Cow::Owned(crawl) = &mut saved.crawl {
            crawl.edges = Vec::new();
        }
        Self { saved, linked_from }
    }

    pub fn crawl(&self) -> &CrawlResult {
        &self.saved.crawl
    }

    fn settings(&self) -> &Settings {
        &self.saved.crawl.settings
    }

    /// Whether it ended before it had seen everything.
    pub fn is_cut(&self) -> bool {
        self.crawl().truncated || self.crawl().interrupted
    }

    /// The limit of URLs that it ran into, if that is what cut it.
    pub fn stopped_at(&self) -> Option<usize> {
        let crawl = self.crawl();
        (crawl.truncated && !crawl.interrupted).then_some(crawl.settings.max_pages)
    }

    fn ran(&self, code: &str) -> bool {
        self.saved.rules.run.contains_key(code)
    }

    /// Version 0.1.0 did not look at some things that keep a page out of
    /// search engines.
    fn is_old(&self) -> bool {
        self.saved.format == 0
    }

    /// The sitemaps that could not be read, although they may be there.
    fn unread_sitemaps(&self) -> BTreeSet<&str> {
        let files = self.crawl().sitemaps.iter();
        files
            .filter(|file| match file.status {
                None | Some(429 | 500..=599) => true,
                Some(200) => file.error.is_some(),
                Some(_) => false,
            })
            .map(|file| file.url.as_str())
            .collect()
    }
}

/// Which of the two crawls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Which {
    First,
    Second,
}

/// Why a crawl may not know a URL that the other one has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Unseen {
    /// It did not test the links to other sites.
    External,
    /// It did not ask for CSS, scripts nor fonts.
    Resources,
    /// Only one of the two followed links, or read only the sitemaps.
    Mode,
    /// It was not in its list of URLs.
    List,
    /// It is further than the limit of clicks.
    Depth,
    /// The crawls did not include and exclude the same URLs.
    Filters,
    /// To that crawl, that host was another site.
    Subdomains,
    /// It obeyed robots.txt, and the other one did not.
    Robots,
    /// It did not read the sitemaps, or some could not be read.
    Sitemaps,
    /// They did not start on the same page.
    Start,
    /// It ended before.
    Cut,
    /// It has the URL, but its version did not look at what now keeps it out of
    /// search engines.
    Version,
}

impl Unseen {
    /// Its name in the CSV: a public interface.
    pub fn code(self) -> &'static str {
        match self {
            Unseen::External => "check_external",
            Unseen::Resources => "check_resources",
            Unseen::Mode => "mode",
            Unseen::List => "list",
            Unseen::Depth => "max_depth",
            Unseen::Filters => "filters",
            Unseen::Subdomains => "include_subdomains",
            Unseen::Robots => "respect_robots",
            Unseen::Sitemaps => "sitemaps",
            Unseen::Start => "start_url",
            Unseen::Cut => "cut",
            Unseen::Version => "version",
        }
    }
}

/// What is compared of a URL that both crawls have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Field {
    /// The status, whether it answered and whether robots.txt blocks it.
    Answer,
    Redirect,
    /// Whether it can be indexed, and why not.
    Indexing,
    Canonical,
    Title,
    Description,
    Heading,
}

/// The way in which a page stops being, or starts to be, one that can be
/// indexed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Step {
    Broken,
    Noindex,
    Blocked,
    Canonical,
    Unreadable,
    Refresh,
    /// The address gives something that is not a web page.
    NotAPage,
    Redirect,
    /// Not in the second crawl, which would have found it.
    Gone,
    /// The second crawl did not get to it.
    NotReached,
    /// It is out, but the first crawl would not have noticed if it already was.
    OutUnknown,
    /// It could not be indexed before.
    Back,
    Added,
    /// The first crawl did not get to it.
    Appeared,
    /// It is in, but the second crawl would not have noticed if it were not.
    InUnknown,
}

impl Step {
    /// In the order they are told.
    pub const ALL: [Step; 15] = [
        Step::Broken,
        Step::Noindex,
        Step::Blocked,
        Step::Canonical,
        Step::Unreadable,
        Step::Refresh,
        Step::NotAPage,
        Step::Redirect,
        Step::Gone,
        Step::NotReached,
        Step::OutUnknown,
        Step::Back,
        Step::Added,
        Step::Appeared,
        Step::InUnknown,
    ];

    pub fn is_entry(self) -> bool {
        self >= Step::Back
    }

    /// Whether it is a page lost. One that redirects is not: that is what is
    /// done with a page that changes address.
    pub fn is_loss(self) -> bool {
        self <= Step::NotAPage || self == Step::Gone
    }

    /// Whether it says something of the site, and not only of the crawls.
    pub fn is_known(self) -> bool {
        use Step::*;
        !matches!(self, NotReached | OutUnknown | Appeared | InUnknown)
    }

    /// The way out of a page that is now like this.
    fn out(page: &Page) -> Self {
        match page.indexability().1 {
            "non-200 status" | "request failed" => Step::Broken,
            "noindex" => Step::Noindex,
            "blocked by robots.txt" => Step::Blocked,
            "canonicalised" => Step::Canonical,
            "unreadable answer" => Step::Unreadable,
            "meta refresh" => Step::Refresh,
            "redirect" => Step::Redirect,
            _ => Step::NotAPage,
        }
    }
}

/// What has happened to a URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fate {
    /// Everything that is compared is as it was.
    Same,
    /// A page that could be indexed, or that now can.
    Step(Step),
    /// A page that could be indexed and still can, with something changed.
    Changed,
    /// The rest are redirects, files, and pages that could not be indexed in
    /// either crawl.
    OtherNew,
    OtherGone,
    OtherChanged,
    /// Only one of the crawls looked at it.
    OtherUnknown,
}

/// A URL in the two crawls.
#[derive(Debug, Clone)]
pub struct Pair<'a> {
    pub url: &'a str,
    pub was: Option<&'a Page>,
    pub now: Option<&'a Page>,
    pub fate: Fate,
    /// The crawl that did not look at it, and why. Without this, a URL that is
    /// not in a crawl was not there to be found.
    pub unseen: Option<(Which, Unseen)>,
    /// What has changed, when it is in both.
    pub changed: Vec<Field>,
}

impl<'a> Pair<'a> {
    pub fn in_crawl(&self, which: Which) -> Option<&'a Page> {
        match which {
            Which::First => self.was,
            Which::Second => self.now,
        }
    }

    pub fn is_same(&self) -> bool {
        self.fate == Fate::Same
    }
}

/// Why it cannot be said that a problem found by only one crawl is new, or
/// solved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Doubt {
    /// The other crawl did not look for it.
    Rule,
    /// The rule does not look for the same thing as it did.
    Revision,
    /// The other crawl did not look at the URL.
    Unseen(Unseen),
    /// They compared with a different limit.
    Limit,
    /// Another rule, which ran in only one of them, tells some of these.
    OtherRule,
    /// It depends on the rest of the site, and they did not see the same.
    Partial,
}

impl Doubt {
    /// Its name in the CSV: a public interface.
    pub fn code(self) -> &'static str {
        match self {
            Doubt::Rule => "rule",
            Doubt::Revision => "rule_revision",
            Doubt::Unseen(why) => why.code(),
            Doubt::Limit => "limit",
            Doubt::OtherRule => "other_rule",
            Doubt::Partial => "whole_site",
        }
    }
}

/// What has happened to a problem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Outcome {
    New,
    Solved,
    /// Its page is no longer there, or can no longer be indexed: nobody looks at
    /// it any more.
    LeftWithPage,
    /// Both crawls found it.
    Still,
    /// Only this crawl found it, and that says nothing.
    NotCompared(Doubt, Which),
}

#[derive(Debug, Clone)]
pub struct Problem<'a> {
    /// As the second crawl tells it or, if it is not there, the first.
    pub issue: &'a Issue,
    pub outcome: Outcome,
}

/// Something that the two crawls did differently.
#[derive(Debug, Clone, PartialEq)]
pub enum Difference {
    /// The first crawl started after the second one.
    Order,
    /// That crawl ended before the end, by its limit of URLs if there is one.
    Cut {
        which: Which,
        limit: Option<usize>,
    },
    /// They started on different pages.
    Start {
        was: String,
        now: String,
    },
    /// This many sitemaps could not be read in that crawl, and in the other yes.
    Sitemaps {
        which: Which,
        files: usize,
    },
    /// This many rules ran only in that crawl.
    Rules {
        only_in: Which,
        count: usize,
    },
    /// This many rules do not look for the same as before.
    Revisions {
        count: usize,
    },
    /// One of the crawls is of version 0.1.0, and this many pages cannot be
    /// compared because of what it did not look at.
    Version {
        which: Which,
        pages: usize,
    },
    Limit {
        name: String,
        was: u64,
        now: u64,
    },
    Setting {
        name: &'static str,
        was: Value,
        now: Value,
    },
}

/// The value of a setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Flag(bool),
    /// `None` when there is no limit.
    Number(Option<u32>),
    Texts(Vec<String>),
    Mode(Mode),
}

/// The answer to "how is it going?".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    /// Nothing has changed.
    Same,
    /// Something has, and it is neither good nor bad.
    Calm,
    Better,
    Mixed,
    Worse,
}

impl Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Same => "same",
            Verdict::Calm => "calm",
            Verdict::Better => "better",
            Verdict::Mixed => "mixed",
            Verdict::Worse => "worse",
        }
    }
}

/// What the verdict comes from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    /// Pages that could be indexed in each crawl.
    pub start: usize,
    pub end: usize,
    pub lost: usize,
    pub redirected: usize,
    pub back: usize,
    pub added: usize,
    pub changed: usize,
    pub errors_new: usize,
    pub errors_solved: usize,
    /// URLs that both crawls have, and the ones that are the same.
    pub compared: usize,
    pub same: usize,
}

#[derive(Debug, Clone)]
pub struct Diff<'a> {
    pub was: &'a Side<'a>,
    pub now: &'a Side<'a>,
    pub verdict: Verdict,
    pub counts: Counts,
    pub differences: Vec<Difference>,
    /// Every URL of the two crawls, in alphabetical order.
    pub pairs: Vec<Pair<'a>>,
    /// Every problem, once, in the order of the rules and then of the URLs.
    pub problems: Vec<Problem<'a>>,
}

impl<'a> Diff<'a> {
    pub fn having(&self, fate: Fate) -> impl Iterator<Item = &Pair<'a>> {
        self.pairs.iter().filter(move |pair| pair.fate == fate)
    }

    pub fn with(&self, outcome: Outcome) -> impl Iterator<Item = &Problem<'a>> {
        self.problems.iter().filter(move |p| p.outcome == outcome)
    }

    /// Whether the two crawls looked at the site in the same way.
    pub fn looked_alike(&self) -> bool {
        self.differences.iter().all(|d| *d == Difference::Order)
    }

    /// The most serious of the new problems.
    pub fn worst_new(&self) -> Option<Severity> {
        self.with(Outcome::New).map(|p| p.issue.severity).min()
    }
}

/// Refuse two crawls that are not of the same site. `http` and `https`, and with
/// `www.` and without it, are the same one, as they are for a crawl.
pub fn check_same_site(was: &str, now: &str) -> Result<()> {
    if place(was) != place(now) {
        bail!(
            "they are crawls of two different sites, {was} and {now}: only two crawls of the \
             same one can be compared"
        );
    }
    Ok(())
}

fn place(seed: &str) -> Option<(String, Option<u16>)> {
    let url = Url::parse(seed).ok()?;
    Some((strip_www(url.host_str()?).to_string(), url.port()))
}

pub fn compare<'a>(was: &'a Side<'a>, now: &'a Side<'a>) -> Result<Diff<'a>> {
    check_same_site(&was.crawl().seed, &now.crawl().seed)?;
    let (reach_was, reach_now) = (Reach::new(was, now), Reach::new(now, was));
    let looks = Looks {
        was,
        now,
        one_is_old: was.is_old() != now.is_old(),
        reach_was,
        reach_now,
    };
    let pairs = looks.pairs();
    let by_url = pairs.iter().map(|pair| (pair.url, pair)).collect();
    let problems = Findings {
        looks: &looks,
        by_url,
        same_site: looks.same_site(),
    }
    .problems();
    let counts = Counts::new(&pairs, &problems);
    let differences = differences(&looks, &pairs);
    Ok(Diff {
        was,
        now,
        verdict: counts.verdict(&pairs, &problems),
        counts,
        differences,
        pairs,
        problems,
    })
}

impl Counts {
    fn new(pairs: &[Pair], problems: &[Problem]) -> Self {
        let mut counts = Self::default();
        for pair in pairs {
            counts.start += usize::from(pair.was.is_some_and(can_be_indexed));
            counts.end += usize::from(pair.now.is_some_and(can_be_indexed));
            counts.compared += usize::from(pair.was.is_some() && pair.now.is_some());
            match pair.fate {
                Fate::Same => counts.same += 1,
                Fate::Changed => counts.changed += 1,
                Fate::Step(Step::Redirect) => counts.redirected += 1,
                Fate::Step(Step::Back) => counts.back += 1,
                Fate::Step(Step::Added) => counts.added += 1,
                Fate::Step(step) if step.is_loss() => counts.lost += 1,
                _ => {}
            }
        }
        let errors = |outcome| {
            let found = problems.iter().filter(|p| p.outcome == outcome);
            found
                .filter(|p| p.issue.severity == Severity::Error)
                .count()
        };
        counts.errors_new = errors(Outcome::New);
        counts.errors_solved = errors(Outcome::Solved);
        counts
    }

    /// Only the pages that can be indexed and the errors decide it.
    fn verdict(&self, pairs: &[Pair], problems: &[Problem]) -> Verdict {
        let worse = self.lost + self.errors_new > 0;
        let better = self.back + self.errors_solved > 0;
        let changed = || {
            pairs.iter().any(|pair| match pair.fate {
                Fate::Same | Fate::OtherUnknown => false,
                Fate::Step(step) => step.is_known(),
                _ => true,
            }) || problems.iter().any(|problem| {
                use Outcome::*;
                matches!(problem.outcome, New | Solved | LeftWithPage)
            })
        };
        match (worse, better) {
            (true, true) => Verdict::Mixed,
            (true, false) => Verdict::Worse,
            (false, true) => Verdict::Better,
            (false, false) if changed() => Verdict::Calm,
            (false, false) => Verdict::Same,
        }
    }
}

/// Whether it is a page of the site that a search engine could index.
pub fn can_be_indexed(page: &Page) -> bool {
    page.internal && page.html.is_some() && page.indexability().0
}

/// Whether a page can be indexed, and why not, with what version 0.1.0 looked
/// at.
fn indexability_as_in_0_1(page: &Page) -> (bool, &'static str) {
    let (indexable, why) = page.indexability();
    match why {
        "unreadable answer" | "canonicalised" | "meta refresh" => match canonical_in_html(page) {
            Some(canonical) if canonical != page.url => (false, "canonicalised"),
            _ => (true, ""),
        },
        _ => (indexable, why),
    }
}

fn canonical_in_html(page: &Page) -> Option<&str> {
    page.html.as_ref()?.canonical.as_deref()
}

/// What one of the crawls, `this`, could see of what the other one saw.
struct Reach<'a> {
    this: &'a Side<'a>,
    other: &'a Side<'a>,
    /// Some sitemap could not be read here, and in the other yes.
    lacks_sitemap: bool,
    /// They started on the same page, or on the same one with `https`.
    same_start: bool,
    /// Some URL was left out by robots.txt.
    blocked: bool,
}

impl<'a> Reach<'a> {
    fn new(this: &'a Side<'a>, other: &'a Side<'a>) -> Self {
        let theirs = other.unread_sitemaps();
        Self {
            this,
            other,
            lacks_sitemap: this.unread_sitemaps().iter().any(|f| !theirs.contains(f)),
            same_start: start(&this.crawl().seed) == start(&other.crawl().seed),
            blocked: this.crawl().pages.iter().any(|p| p.blocked_by_robots),
        }
    }

    /// Why this crawl may not have `page`, which the other one has. `None` when
    /// it would have found it.
    fn lacks(&self, page: &Page) -> Option<Unseen> {
        let (this, other) = (self.this.settings(), self.other.settings());
        if !page.internal && !this.check_external {
            return Some(Unseen::External);
        }
        if page.loaded.is_some() && !this.check_resources {
            return Some(Unseen::Resources);
        }
        if this.mode != other.mode {
            return Some(Unseen::Mode);
        }
        if this.mode == Mode::List {
            return Some(Unseen::List);
        }
        let too_far = |max| page.depth.is_none_or(|depth| depth > max);
        if page.internal && this.max_depth.is_some_and(too_far) {
            return Some(Unseen::Depth);
        }
        if (&this.include, &this.exclude) != (&other.include, &other.exclude) {
            return Some(Unseen::Filters);
        }
        if !this.include_subdomains && other.include_subdomains && self.is_of_a_subdomain(page) {
            return Some(Unseen::Subdomains);
        }
        // What only a blocked page links to is not known either.
        if this.respect_robots && !other.respect_robots && self.blocked {
            return Some(Unseen::Robots);
        }
        let in_sitemaps = page.internal && page.depth.is_none();
        if in_sitemaps && (!this.use_sitemaps || self.lacks_sitemap) {
            return Some(Unseen::Sitemaps);
        }
        if !self.same_start {
            return Some(Unseen::Start);
        }
        self.this.is_cut().then_some(Unseen::Cut)
    }

    fn is_of_a_subdomain(&self, page: &Page) -> bool {
        place(&page.url).map(|place| place.0) != place(&self.this.crawl().seed).map(|place| place.0)
    }

    /// Why what this crawl has of a URL does not count: it did not look at it as
    /// the other did.
    fn ignores(&self, here: &Page, there: &Page) -> Option<Unseen> {
        let (this, other) = (self.this.settings(), self.other.settings());
        if here.blocked_by_robots && this.respect_robots && !other.respect_robots {
            return Some(Unseen::Robots);
        }
        // Of another site only the answer is asked for.
        (!here.internal && there.internal).then_some(Unseen::Subdomains)
    }
}

/// A start URL without what does not change where a crawl gets to.
fn start(seed: &str) -> Option<(String, String)> {
    let url = Url::parse(seed).ok()?;
    let host = strip_www(url.host_str()?).to_string();
    Some((host, url[url::Position::BeforePath..].to_string()))
}

/// The two crawls, and what each one could see.
struct Looks<'a> {
    was: &'a Side<'a>,
    now: &'a Side<'a>,
    one_is_old: bool,
    reach_was: Reach<'a>,
    reach_now: Reach<'a>,
}

impl<'a> Looks<'a> {
    fn pairs(&self) -> Vec<Pair<'a>> {
        let mut found: BTreeMap<&str, [Option<&Page>; 2]> = BTreeMap::new();
        for (i, side) in [self.was, self.now].into_iter().enumerate() {
            for page in &side.crawl().pages {
                found.entry(&page.url).or_default()[i] = Some(page);
            }
        }
        let pairs = found.into_iter();
        pairs
            .map(|(url, [was, now])| self.pair(url, was, now))
            .collect()
    }

    fn pair(&self, url: &'a str, mut was: Option<&'a Page>, mut now: Option<&'a Page>) -> Pair<'a> {
        let mut unseen = match (was, now) {
            (Some(was), None) => self.reach_now.lacks(was).map(|why| (Which::Second, why)),
            (None, Some(now)) => self.reach_was.lacks(now).map(|why| (Which::First, why)),
            (Some(before), Some(after)) => {
                if let Some(why) = self.reach_was.ignores(before, after) {
                    was = None;
                    Some((Which::First, why))
                } else if let Some(why) = self.reach_now.ignores(after, before) {
                    now = None;
                    Some((Which::Second, why))
                } else {
                    None
                }
            }
            (None, None) => None,
        };
        let changed = match (was, now) {
            (Some(was), Some(now)) => self.changed(was, now),
            _ => Vec::new(),
        };
        let was_in = was.is_some_and(can_be_indexed);
        let now_in = now.is_some_and(can_be_indexed);
        // They differ, but not in anything that both looked at.
        if self.one_is_old
            && let (Some(was), Some(now)) = (was, now)
            && was_in != now_in
            && indexability_as_in_0_1(was).0 == indexability_as_in_0_1(now).0
        {
            let old = if self.was.is_old() {
                Which::First
            } else {
                Which::Second
            };
            unseen = Some((old, Unseen::Version));
        }
        let fate = match (was_in, now_in, was, now) {
            (true, true, ..) if changed.is_empty() => Fate::Same,
            (true, true, ..) => Fate::Changed,
            (true, false, _, None) if unseen.is_some() => Fate::Step(Step::NotReached),
            (true, false, _, None) => Fate::Step(Step::Gone),
            (true, false, ..) if unseen.is_some() => Fate::Step(Step::OutUnknown),
            (true, false, _, Some(now)) => Fate::Step(Step::out(now)),
            (false, true, None, _) if unseen.is_some() => Fate::Step(Step::Appeared),
            (false, true, None, _) => Fate::Step(Step::Added),
            (false, true, ..) if unseen.is_some() => Fate::Step(Step::InUnknown),
            (false, true, ..) => Fate::Step(Step::Back),
            (false, false, Some(_), Some(_)) if changed.is_empty() => Fate::Same,
            (false, false, Some(_), Some(_)) => Fate::OtherChanged,
            _ if unseen.is_some() => Fate::OtherUnknown,
            (false, false, None, _) => Fate::OtherNew,
            (false, false, _, None) => Fate::OtherGone,
        };
        Pair {
            url,
            was,
            now,
            fate,
            unseen,
            changed,
        }
    }

    fn changed(&self, was: &Page, now: &Page) -> Vec<Field> {
        let answer = |page: &Page| (page.status, page.status.is_none() && page.error.is_some());
        let indexing = |page: &Page| {
            let (indexable, why) = if self.one_is_old {
                indexability_as_in_0_1(page)
            } else {
                page.indexability()
            };
            page.internal
                .then_some((page.html.is_some() && indexable, why))
        };
        let mut changed = Vec::new();
        let mut note = |field, differs: bool| {
            if differs {
                changed.push(field);
            }
        };
        note(
            Field::Answer,
            answer(was) != answer(now) || was.blocked_by_robots != now.blocked_by_robots,
        );
        note(Field::Redirect, was.redirect_to != now.redirect_to);
        note(Field::Indexing, indexing(was) != indexing(now));
        // A page that is not read has no title to lose.
        if let (Some(html_was), Some(html_now)) = (&was.html, &now.html) {
            let canonical = |page: &'_ Page| {
                let found = if self.one_is_old {
                    canonical_in_html(page)
                } else {
                    page.canonical()
                };
                found.map(String::from)
            };
            // One that is empty says as much as one that is not there.
            let text = |text: &Option<String>| text.clone().filter(|text| !text.is_empty());
            note(Field::Canonical, canonical(was) != canonical(now));
            note(Field::Title, text(&html_was.title) != text(&html_now.title));
            note(
                Field::Description,
                text(&html_was.description) != text(&html_now.description),
            );
            note(Field::Heading, html_was.h1 != html_now.h1);
        }
        changed
    }

    /// Whether the two crawls had the same pages within reach. When they did
    /// not, what is said of a page by looking at the others is not the same.
    fn same_site(&self) -> bool {
        let (was, now) = (self.was.settings(), self.now.settings());
        let scope = |settings: &Settings| {
            (
                settings.mode,
                settings.max_depth,
                settings.include_subdomains,
                settings.respect_robots,
            )
        };
        let same = !self.was.is_cut()
            && !self.now.is_cut()
            && scope(was) == scope(now)
            && was.include == now.include
            && was.exclude == now.exclude
            && self.reach_was.same_start
            && self.same_sitemaps();
        // The list itself is not saved, only what came of it.
        same && (was.mode != Mode::List || self.was.asked_for() == self.now.asked_for())
    }

    fn same_sitemaps(&self) -> bool {
        self.was.settings().use_sitemaps == self.now.settings().use_sitemaps
            && !self.reach_was.lacks_sitemap
            && !self.reach_now.lacks_sitemap
    }
}

impl Side<'_> {
    fn asked_for(&self) -> BTreeSet<&str> {
        let pages = self.crawl().pages.iter().filter(|page| page.internal);
        pages.map(|page| page.url.as_str()).collect()
    }
}

/// The problems of the two crawls, one against the other.
struct Findings<'a, 'b> {
    looks: &'b Looks<'a>,
    by_url: HashMap<&'a str, &'b Pair<'a>>,
    same_site: bool,
}

impl<'a> Findings<'a, '_> {
    fn problems(&self) -> Vec<Problem<'a>> {
        // Two redirects that lead into one loop are one problem.
        let distinct = |side: &'a Side<'a>| {
            let mut seen = HashSet::new();
            let mut issues: Vec<&Issue> = side.saved.issues.iter().collect();
            issues.retain(|issue| seen.insert(identity(issue)));
            (issues, seen)
        };
        let (before, keys_before) = distinct(self.looks.was);
        let (after, keys_after) = distinct(self.looks.now);
        let (still, only_now): (Vec<&Issue>, Vec<&Issue>) = after
            .into_iter()
            .partition(|issue| keys_before.contains(&identity(issue)));
        let mut only_was = before;
        only_was.retain(|issue| !keys_after.contains(&identity(issue)));

        let mut problems: Vec<Problem> = still
            .into_iter()
            .map(|issue| Problem {
                issue,
                outcome: Outcome::Still,
            })
            .collect();
        for issue in only_now {
            // The same chain, which now begins before or after.
            let same = |old: &&Issue| is_same_chain(old, issue);
            let chain = chain(issue).and_then(|_| only_was.iter().position(same));
            let outcome = match (chain, self.doubt(issue, Which::Second)) {
                (Some(old), _) => {
                    only_was.remove(old);
                    Outcome::Still
                }
                (None, Some(doubt)) => Outcome::NotCompared(doubt, Which::Second),
                (None, None) => Outcome::New,
            };
            problems.push(Problem { issue, outcome });
        }
        for issue in only_was {
            let outcome = match self.doubt(issue, Which::First) {
                Some(doubt) => Outcome::NotCompared(doubt, Which::First),
                None if self.has_left(issue) => Outcome::LeftWithPage,
                None => Outcome::Solved,
            };
            problems.push(Problem { issue, outcome });
        }

        let place: HashMap<&str, usize> = RULES
            .iter()
            .enumerate()
            .map(|(i, rule)| (rule.code, i))
            .collect();
        // The rules of a later version go after the ones that are known.
        let place = |issue: &Issue| place.get(&*issue.code).copied().unwrap_or(usize::MAX);
        problems.sort_by(|a, b| {
            let (a, b) = (a.issue, b.issue);
            let by_rule = (a.severity, place(a), &a.code).cmp(&(b.severity, place(b), &b.code));
            by_rule.then_with(|| (&a.url, a.key()).cmp(&(&b.url, b.key())))
        });
        problems
    }

    /// Why it says nothing that the crawl `found_by` has this problem and the
    /// other one does not. `None` when it does say something.
    fn doubt(&self, issue: &Issue, found_by: Which) -> Option<Doubt> {
        let code = &*issue.code;
        let Looks { was, now, .. } = self.looks;
        let (here, there) = match found_by {
            Which::First => (was, now),
            Which::Second => (now, was),
        };
        if !there.ran(code) {
            return Some(Doubt::Rule);
        }
        // A crawl that was cut finds some of what a rule looks for, without
        // having finished: then there is no revision here.
        let (mine, theirs) = (&here.saved.rules, &there.saved.rules);
        if mine.run.get(code).is_some_and(|n| *n != theirs.run[code]) {
            return Some(Doubt::Revision);
        }

        // A rule of a later version could need anything.
        let needs = rule_for(code).map_or(&[Need::WholeSite, Need::Sitemaps][..], |r| r.needs);
        let differs = |need: &Need| match need {
            Need::Limit(limit) => mine.limits.get(limit.name) != theirs.limits.get(limit.name),
            _ => false,
        };
        if needs.iter().any(differs) {
            return Some(Doubt::Limit);
        }
        if let Some(why) = named(issue).find_map(|url| self.not_seen(url, found_by)) {
            return Some(Doubt::Unseen(why));
        }
        let was_told = |need: &Need| match need {
            Need::Rule(other) => here.ran(other) != there.ran(other),
            _ => false,
        };
        if needs.iter().any(was_told) {
            return Some(Doubt::OtherRule);
        }
        let partial = needs.iter().any(|need| match need {
            Need::WholeSite => !self.same_site,
            Need::Sitemaps => !self.looks.same_sitemaps(),
            Need::Limit(_) | Need::Rule(_) => false,
        });
        let same_files = was.settings().check_resources == now.settings().check_resources;
        (partial || is_about_files(issue) && !same_files).then_some(Doubt::Partial)
    }

    /// Why the other crawl did not look at `url`, which `here` has.
    fn not_seen(&self, url: &str, here: Which) -> Option<Unseen> {
        let pair = self.by_url.get(url)?;
        let (which, why) = pair.unseen?;
        (which != here && why != Unseen::Version).then_some(why)
    }

    /// Whether the page of a problem that is no longer found has stopped being
    /// looked at. What it had wrong was not fixed: it left with it.
    fn has_left(&self, issue: &Issue) -> bool {
        let mut pages = match &issue.data {
            // Any of its pages is enough to know that it was not fixed.
            Detail::Redirects(redirects::Finding::Refresh { others, .. }) => {
                let pages = std::iter::once(&issue.url).chain(others);
                pages.map(String::as_str).collect()
            }
            // It is about a server, and not about the example.
            _ if issue.about.is_some() => vec![],
            _ => vec![issue.url.as_str()],
        };
        pages.retain(|url| self.by_url.contains_key(url));
        !pages.is_empty() && pages.iter().all(|url| self.page_has_left(url, &issue.code))
    }

    fn page_has_left(&self, url: &str, code: &str) -> bool {
        let pair = self.by_url[url];
        let Some(was) = pair.was.filter(|page| page.internal && page.html.is_some()) else {
            return false;
        };
        let Some(now) = pair.now else {
            return true;
        };
        // What these rules ask for is precisely that.
        let is_the_fix = match code {
            "soft-404" => matches!(now.status, Some(404 | 410)),
            "meta-refresh" | "meta-refresh-loop" => now.is_redirect(),
            _ => false,
        };
        !is_the_fix && (now.html.is_none() || can_be_indexed(was) && !can_be_indexed(now))
    }
}

fn identity(issue: &Issue) -> (&str, &str) {
    (&issue.code, issue.key())
}

/// The URLs without which a problem would not be told: where it is, and the
/// ones that it goes through.
fn named(issue: &Issue) -> impl Iterator<Item = &str> {
    let through: &[String] = match &issue.data {
        Detail::Redirects(
            redirects::Finding::Chain { redirect_path, .. }
            | redirects::Finding::Loop { redirect_path },
        ) => redirect_path,
        Detail::Indexing(indexing::Finding::BrokenCanonical { canonical, .. }) => {
            std::slice::from_ref(canonical)
        }
        _ => &[],
    };
    [issue.url.as_str(), issue.key()]
        .into_iter()
        .chain(through.iter().map(String::as_str))
}

/// Whether both are the same chain of redirects, told on another of its URLs
/// because now something else leads to it, or no longer does.
fn is_same_chain(a: &Issue, b: &Issue) -> bool {
    match (chain(a), chain(b)) {
        (Some(from_a), Some(from_b)) => from_a.contains(&b.url) || from_b.contains(&a.url),
        _ => false,
    }
}

fn chain(issue: &Issue) -> Option<&[String]> {
    match &issue.data {
        Detail::Redirects(redirects::Finding::Chain { redirect_path, .. }) => Some(redirect_path),
        _ => None,
    }
}

/// Whether it is about the CSS or the scripts of a server.
fn is_about_files(issue: &Issue) -> bool {
    use resources::{Finding, Group};
    matches!(&issue.data, Detail::Resources(
        Finding::Group(Group { kind, .. }) | Finding::Cache { group: Group { kind, .. }, .. }
    ) if *kind != Kind::Page)
}

/// How the crawls themselves differ, in what changes what they see.
fn differences(looks: &Looks, pairs: &[Pair]) -> Vec<Difference> {
    let Looks { was, now, .. } = *looks;
    let sides = [(Which::First, was), (Which::Second, now)];
    let mut found = Vec::new();
    // Instants, and not texts: each one can have its own time zone.
    let started = |side: &Side| DateTime::parse_from_rfc3339(&side.crawl().started).ok();
    if let (Some(was), Some(now)) = (started(was), started(now))
        && was > now
    {
        found.push(Difference::Order);
    }
    for (which, side) in sides {
        if side.is_cut() {
            let limit = side.stopped_at();
            found.push(Difference::Cut { which, limit });
        }
    }
    if !looks.reach_was.same_start {
        found.push(Difference::Start {
            was: was.crawl().seed.clone(),
            now: now.crawl().seed.clone(),
        });
    }
    for ((which, side), (_, other)) in [(sides[0], sides[1]), (sides[1], sides[0])] {
        let files = side.unread_sitemaps();
        let files = files.difference(&other.unread_sitemaps()).count();
        if files > 0 {
            found.push(Difference::Sitemaps { which, files });
        }
    }
    let (ran_was, ran_now) = (&was.saved.rules.run, &now.saved.rules.run);
    for (only_in, here, there) in [
        (Which::Second, ran_now, ran_was),
        (Which::First, ran_was, ran_now),
    ] {
        let count = here.keys().filter(|code| !there.contains_key(*code));
        let count = count.count();
        if count > 0 {
            found.push(Difference::Rules { only_in, count });
        }
    }
    let revised = ran_now
        .iter()
        .filter(|(code, revision)| ran_was.get(*code).is_some_and(|old| old != *revision));
    let count = revised.count();
    if count > 0 {
        found.push(Difference::Revisions { count });
    }
    let unknown = |pair: &&Pair| matches!(pair.unseen, Some((_, Unseen::Version)));
    let pages = pairs.iter().filter(unknown).count();
    if pages > 0 {
        let which = if was.is_old() {
            Which::First
        } else {
            Which::Second
        };
        found.push(Difference::Version { which, pages });
    }

    for (name, now) in &now.saved.rules.limits {
        if let Some(was) = was.saved.rules.limits.get(name).filter(|was| *was != now) {
            found.push(Difference::Limit {
                name: name.to_string(),
                was: *was,
                now: *now,
            });
        }
    }
    for ((name, was), (_, now)) in settings(was.settings())
        .into_iter()
        .zip(settings(now.settings()))
    {
        if was != now {
            found.push(Difference::Setting { name, was, now });
        }
    }
    found
}

/// The settings that change what a crawl sees, or what the site answers. The
/// others only make it faster or slower.
fn settings(settings: &Settings) -> [(&'static str, Value); 12] {
    // A version says its number in the User-Agent, and that is nobody's choice.
    let own = format!("{NAME}/");
    let agent = Some(settings.user_agent.clone()).filter(|agent| !agent.starts_with(&own));
    [
        ("mode", Value::Mode(settings.mode)),
        ("max_depth", Value::Number(settings.max_depth)),
        ("respect_robots", Value::Flag(settings.respect_robots)),
        ("use_sitemaps", Value::Flag(settings.use_sitemaps)),
        ("check_external", Value::Flag(settings.check_external)),
        ("check_resources", Value::Flag(settings.check_resources)),
        (
            "include_subdomains",
            Value::Flag(settings.include_subdomains),
        ),
        ("include", Value::Texts(settings.include.clone())),
        ("exclude", Value::Texts(settings.exclude.clone())),
        ("user_agent", Value::Texts(agent.into_iter().collect())),
        ("headers", Value::Texts(settings.headers.clone())),
        ("credentials", Value::Flag(settings.credentials)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::analyze;
    use crate::checks::testing::{crawl, good, link, redirect, status};
    use crate::model::{Loaded, MetaRefresh, SitemapFile};
    use crate::saved;

    fn at(path: &str) -> String {
        format!("https://a.com{path}")
    }

    fn page(path: &str) -> Page {
        good(&at(path))
    }

    /// A page with `change`.
    fn but(path: &str, change: impl FnOnce(&mut Page)) -> Page {
        let mut page = page(path);
        change(&mut page);
        page
    }

    fn titled(path: &str, title: &str) -> Page {
        but(path, |page| {
            page.html.as_mut().unwrap().title = Some(title.into());
        })
    }

    fn untitled(path: &str) -> Page {
        but(path, |page| {
            let html = page.html.as_mut().unwrap();
            (html.title, html.title_count) = (None, 0);
        })
    }

    fn noindex(path: &str) -> Page {
        but(path, |page| page.x_robots_tag = Some("noindex".into()))
    }

    fn blocked(path: &str) -> Page {
        Page {
            status: None,
            blocked_by_robots: true,
            ..status(&at(path), 200)
        }
    }

    fn external(url: &str, answer: u16) -> Page {
        Page {
            internal: false,
            depth: None,
            ..status(url, answer)
        }
    }

    /// The start page and `pages`.
    fn site(pages: Vec<Page>) -> CrawlResult {
        let home = but("/", |page| page.depth = Some(0));
        crawl([vec![home], pages].concat(), vec![])
    }

    fn compared<T>(was: &CrawlResult, now: &CrawlResult, look: impl FnOnce(&Diff) -> T) -> T {
        let (issues_was, issues_now) = (analyze(was), analyze(now));
        let was = Side::new(Saved::new(was, &issues_was));
        let now = Side::new(Saved::new(now, &issues_now));
        let diff = compare(&was, &now).unwrap();
        adds_up(&diff);
        look(&diff)
    }

    /// What is true of any two crawls.
    fn adds_up(diff: &Diff) {
        let steps = |entry: bool| {
            let steps = Step::ALL.into_iter().filter(|s| s.is_entry() == entry);
            steps
                .map(|step| diff.having(Fate::Step(step)).count())
                .sum::<usize>()
        };
        let counts = diff.counts;
        assert_eq!(counts.start - steps(false) + steps(true), counts.end);

        let distinct = |side: &Side| {
            let keys: HashSet<_> = side.saved.issues.iter().map(identity).collect();
            keys.len()
        };
        let count = |wanted: fn(Outcome) -> bool| {
            let found = diff.problems.iter().filter(|p| wanted(p.outcome));
            found.count()
        };
        use Outcome::*;
        assert_eq!(
            count(|o| matches!(
                o,
                Still | Solved | LeftWithPage | NotCompared(_, Which::First)
            )),
            distinct(diff.was)
        );
        assert_eq!(
            count(|o| matches!(o, Still | New | NotCompared(_, Which::Second))),
            distinct(diff.now)
        );
    }

    /// What has happened to each URL that is not the same.
    fn fates(diff: &Diff) -> Vec<(String, Fate)> {
        let changed = diff.pairs.iter().filter(|pair| !pair.is_same());
        changed
            .map(|pair| (pair.url.replace("https://a.com", ""), pair.fate))
            .collect()
    }

    fn outcome(diff: &Diff, code: &str) -> Vec<Outcome> {
        let found = diff.problems.iter().filter(|p| p.issue.code == code);
        found.map(|problem| problem.outcome).collect()
    }

    fn fate_of(was: &CrawlResult, now: &CrawlResult) -> Vec<(String, Fate)> {
        compared(was, now, fates)
    }

    fn outcomes(was: &CrawlResult, now: &CrawlResult, code: &str) -> Vec<Outcome> {
        compared(was, now, |diff| outcome(diff, code))
    }

    #[test]
    fn nothing_changed() {
        let site = site(vec![page("/a"), untitled("/b"), status(&at("/c"), 404)]);
        compared(&site, &site, |diff| {
            assert_eq!(diff.verdict, Verdict::Same);
            assert_eq!(fates(diff), []);
            assert_eq!(diff.differences, []);
            assert_eq!((diff.counts.compared, diff.counts.same), (4, 4));
            assert!(!diff.problems.is_empty());
            assert!(diff.problems.iter().all(|p| p.outcome == Outcome::Still));
            assert_eq!(diff.worst_new(), None);
        });
    }

    #[test]
    fn every_way_out_and_in() {
        let canonical = but("/canonical", |page| {
            page.html.as_mut().unwrap().canonical = Some(at("/"));
        });
        let refresh = but("/refresh", |page| {
            page.html.as_mut().unwrap().meta_refresh = Some(MetaRefresh {
                seconds: 0,
                url: at("/"),
            });
        });
        let unreadable = but("/unreadable", |page| page.error = Some("cut".into()));
        let pdf = Page {
            content_type: Some("application/pdf".into()),
            ..status(&at("/file"), 200)
        };
        let dead = Page {
            status: None,
            error: Some("timed out".into()),
            ..status(&at("/dead"), 200)
        };
        let out = [
            (status(&at("/broken"), 500), Step::Broken),
            (dead, Step::Broken),
            (noindex("/noindex"), Step::Noindex),
            (blocked("/blocked"), Step::Blocked),
            (canonical, Step::Canonical),
            (unreadable, Step::Unreadable),
            (refresh, Step::Refresh),
            (pdf, Step::NotAPage),
            (redirect(&at("/moved"), &at("/")), Step::Redirect),
        ];
        let healthy = out.iter().map(|(p, _)| good(&p.url));
        let healthy: Vec<Page> = healthy.chain([page("/gone"), page("/same")]).collect();
        let out_now: Vec<Page> = out.iter().map(|(page, _)| page.clone()).collect();
        let was = site(healthy);
        let now = site([out_now, vec![page("/same"), page("/new")]].concat());
        compared(&was, &now, |diff| {
            for (page, step) in &out {
                let pair = diff.pairs.iter().find(|pair| pair.url == page.url);
                assert_eq!(pair.unwrap().fate, Fate::Step(*step), "{}", page.url);
            }
            let count = |step| diff.having(Fate::Step(step)).count();
            assert_eq!((count(Step::Gone), count(Step::Added)), (1, 1));
            let counts = diff.counts;
            assert_eq!((counts.start, counts.end), (12, 3));
            assert_eq!((counts.lost, counts.redirected), (9, 1));
            assert_eq!(diff.verdict, Verdict::Worse);
        });
        // And the other way round they all come back.
        compared(&now, &was, |diff| {
            assert_eq!(diff.having(Fate::Step(Step::Back)).count(), 9);
            assert_eq!(diff.verdict, Verdict::Mixed, "/new is not found any more");
        });
    }

    #[test]
    fn a_redirect_or_a_new_page_is_neither_good_nor_bad() {
        let was = site(vec![page("/old"), page("/a")]);
        let now = site(vec![
            redirect(&at("/old"), &at("/new")),
            page("/new"),
            titled("/a", "Another title that is long enough"),
        ]);
        compared(&was, &now, |diff| {
            assert_eq!(diff.verdict, Verdict::Calm);
            assert_eq!(
                fates(diff),
                [
                    ("/a".into(), Fate::Changed),
                    ("/new".into(), Fate::Step(Step::Added)),
                    ("/old".into(), Fate::Step(Step::Redirect)),
                ]
            );
            assert_eq!(diff.pairs[1].changed, [Field::Title]);
        });
    }

    #[test]
    fn the_rest_of_the_urls_are_apart() {
        let was = site(vec![
            redirect(&at("/r"), &at("/")),
            status(&at("/x"), 404),
            noindex("/n"),
        ]);
        let now = site(vec![
            redirect(&at("/r"), &at("/elsewhere")),
            noindex("/n"),
            status(&at("/y"), 404),
        ]);
        assert_eq!(
            fate_of(&was, &now),
            [
                ("/r".into(), Fate::OtherChanged),
                ("/x".into(), Fate::OtherGone),
                ("/y".into(), Fate::OtherNew),
            ]
        );
    }

    #[test]
    fn a_problem_is_new_solved_or_goes_with_its_page() {
        let was = site(vec![
            untitled("/fixed"),
            untitled("/gone"),
            untitled("/out"),
        ]);
        let mut out = untitled("/out");
        out.x_robots_tag = Some("noindex".into());
        out.in_sitemap = false;
        // The rule still looks at a page with noindex.
        let now = site(vec![page("/fixed"), out, untitled("/new")]);
        use Outcome::*;
        // By URL: /fixed, /gone, /new, /out.
        assert_eq!(
            outcomes(&was, &now, "missing-title"),
            [Solved, LeftWithPage, New, Still]
        );
        compared(&was, &now, |diff| {
            assert_eq!(diff.worst_new(), Some(Severity::Error));
            assert_eq!((diff.counts.errors_new, diff.counts.errors_solved), (1, 1));
            assert_eq!(diff.verdict, Verdict::Mixed);
        });

        // One whose rule only looks at what can be indexed.
        let same = "The same title for the two of them";
        let twins = |a: Page| site(vec![a, titled("/b", same)]);
        let mut out = titled("/a", same);
        out.x_robots_tag = Some("noindex".into());
        assert_eq!(
            outcomes(&twins(titled("/a", same)), &twins(out), "duplicate-title"),
            [LeftWithPage, Solved]
        );
    }

    #[test]
    fn what_a_rule_asks_for_is_a_solution() {
        let refresh = but("/r", |page| {
            page.html.as_mut().unwrap().meta_refresh = Some(MetaRefresh {
                seconds: 0,
                url: at("/"),
            });
        });
        let was = site(vec![refresh]);
        let moved = site(vec![redirect(&at("/r"), &at("/"))]);
        let gone = site(vec![]);
        use Outcome::*;
        assert_eq!(outcomes(&was, &moved, "meta-refresh"), [Solved]);
        assert_eq!(outcomes(&was, &gone, "meta-refresh"), [LeftWithPage]);
    }

    #[test]
    fn a_problem_told_on_another_example_is_the_same() {
        let heavy = |path: &str, size| but(path, |page| page.size_bytes = Some(size));
        // The heaviest is the example, and now it is another.
        let was = site(vec![heavy("/a", 90_000), heavy("/b", 50_000)]);
        let now = site(vec![heavy("/a", 40_000), heavy("/b", 50_000)]);
        assert_eq!(
            outcomes(&was, &now, "no-compression"),
            [Outcome::Still],
            "{:?}",
            analyze(&was)
        );
        // A loop is one problem, whoever leads to it.
        let ring = [
            redirect(&at("/1"), &at("/2")),
            redirect(&at("/2"), &at("/1")),
        ];
        let from = |path: &str| redirect(&at(path), &at("/2"));
        let was = site([ring.to_vec(), vec![from("/x"), from("/y")]].concat());
        let now = site([ring.to_vec(), vec![from("/z")]].concat());
        assert_eq!(outcomes(&was, &now, "redirect-loop"), [Outcome::Still]);
    }

    #[test]
    fn a_chain_that_grows_is_the_same() {
        let chain = |paths: &[&str]| {
            let hops = paths.windows(2).map(|w| redirect(&at(w[0]), &at(w[1])));
            site(hops.chain([page("/end")]).collect())
        };
        let short = chain(&["/2", "/3", "/end"]);
        let long = chain(&["/1", "/2", "/3", "/end"]);
        assert_eq!(outcomes(&short, &long, "redirect-chain"), [Outcome::Still]);
        assert_eq!(outcomes(&long, &short, "redirect-chain"), [Outcome::Still]);
        let other = chain(&["/7", "/8", "/end"]);
        assert_eq!(
            outcomes(&short, &other, "redirect-chain"),
            [Outcome::Solved, Outcome::New]
        );
    }

    fn doubts(was: &CrawlResult, now: &CrawlResult, code: &str) -> Vec<(&'static str, Which)> {
        let found = outcomes(was, now, code).into_iter();
        found
            .map(|outcome| match outcome {
                Outcome::NotCompared(doubt, which) => (doubt.code(), which),
                other => panic!("{other:?}"),
            })
            .collect()
    }

    #[test]
    fn a_rule_that_ran_in_only_one() {
        let healthy = site(vec![page("/a")]);
        let mut off = site(vec![untitled("/a")]);
        off.settings.disabled_rules = vec!["missing-title".into()];
        let on = site(vec![untitled("/a")]);
        assert_eq!(
            doubts(&off, &on, "missing-title"),
            [("rule", Which::Second)]
        );
        assert_eq!(doubts(&on, &off, "missing-title"), [("rule", Which::First)]);
        compared(&off, &healthy, |diff| {
            let rules = Difference::Rules {
                only_in: Which::Second,
                count: 1,
            };
            assert_eq!(diff.differences, [rules]);
            assert_eq!(diff.verdict, Verdict::Calm, "the title is another");
        });
    }

    #[test]
    fn another_rule_that_told_some_of_it() {
        // Two addresses of one page.
        let two = |off: &[&'static str]| {
            let same = "The same title for the two of them";
            let mut crawl = site(vec![titled("/a", same), titled("/a/", same)]);
            let off = off.iter().map(|&code| code.into());
            crawl.settings.disabled_rules = off.collect();
            for page in &mut crawl.pages[1..] {
                page.html.as_mut().unwrap().canonical = None;
            }
            crawl
        };
        let found = doubts(
            &two(&[]),
            &two(&["trailing-slash-duplicate"]),
            "duplicate-title",
        );
        assert_eq!(found, [("other_rule", Which::Second); 2]);
    }

    #[test]
    fn a_rule_or_a_limit_that_changed() {
        let long = "A title that is neither short nor long, but says enough";
        let (was, mut now) = (
            site(vec![titled("/a", long)]),
            site(vec![titled("/a", long)]),
        );
        now.settings
            .limits
            .set(&crate::checks::metadata::TITLE_MAX, 30);
        assert_eq!(
            doubts(&was, &now, "title-too-long")[0],
            ("limit", Which::Second)
        );
        compared(&was, &now, |diff| {
            let limit = Difference::Limit {
                name: "title_max".into(),
                was: 60,
                now: 30,
            };
            assert_eq!(diff.differences, [limit]);
            assert_eq!(diff.verdict, Verdict::Same);
        });

        let (was, now) = (site(vec![page("/a")]), site(vec![untitled("/a")]));
        let (none, one) = (analyze(&was), analyze(&now));
        let mut old = Side::new(Saved::new(&was, &none));
        *old.saved.rules.run.get_mut("missing-title").unwrap() += 1;
        let now = Side::new(Saved::new(&now, &one));
        let diff = compare(&old, &now).unwrap();
        assert_eq!(
            outcome(&diff, "missing-title"),
            [Outcome::NotCompared(Doubt::Revision, Which::Second)]
        );
        assert_eq!(diff.differences, [Difference::Revisions { count: 1 }]);
    }

    /// For each reason, a crawl that lacks a URL and the one that has it.
    #[test]
    fn every_reason_not_to_have_a_url() {
        use Unseen::*;
        type Change = fn(&mut CrawlResult);
        let nothing: Change = |_| {};
        let file = Page {
            loaded: Some(Loaded {
                kind: crate::model::LoadKind::Script,
                pages: 1,
                example: at("/"),
                stylesheet: None,
            }),
            ..status(&at("/app.js"), 200)
        };
        let listed = but("/u", |page| page.depth = None);
        let deep = but("/u", |page| page.depth = Some(9));
        let elsewhere = good("https://blog.a.com/");
        let cases: Vec<(Unseen, Page, Change, Change)> = vec![
            (External, external("https://b.com/", 200), nothing, |c| {
                c.settings.check_external = true;
            }),
            (
                Resources,
                file,
                |c| c.settings.check_resources = false,
                nothing,
            ),
            (
                Mode,
                page("/u"),
                |c| c.settings.mode = crate::config::Mode::Sitemap,
                nothing,
            ),
            (
                List,
                page("/u"),
                |c| c.settings.mode = crate::config::Mode::List,
                |c| c.settings.mode = crate::config::Mode::List,
            ),
            (Depth, deep, |c| c.settings.max_depth = Some(3), nothing),
            (
                Filters,
                page("/u"),
                |c| c.settings.exclude = vec!["u".into()],
                nothing,
            ),
            (Subdomains, elsewhere, nothing, |c| {
                c.settings.include_subdomains = true;
            }),
            (
                Robots,
                page("/u"),
                |c| c.pages.push(blocked("/private")),
                |c| c.settings.respect_robots = false,
            ),
            (
                Sitemaps,
                listed.clone(),
                |c| c.settings.use_sitemaps = false,
                nothing,
            ),
            (
                Sitemaps,
                listed,
                |c| c.sitemaps[0].status = Some(503),
                nothing,
            ),
            (Start, page("/u"), |c| c.seed = at("/es/"), nothing),
            (Cut, page("/u"), |c| c.truncated = true, nothing),
            (Cut, page("/u"), |c| c.interrupted = true, nothing),
        ];
        for (why, extra, change_without, change_with) in cases {
            let (mut without, mut with) = (site(vec![]), site(vec![extra.clone()]));
            change_without(&mut without);
            change_with(&mut with);
            let look = |diff: &Diff, which| {
                let pair = diff.pairs.iter().find(|pair| pair.url == extra.url);
                let pair = pair.unwrap();
                assert_eq!(pair.unseen, Some((which, why)), "{}", pair.url);
                assert!(!diff.differences.is_empty() || why == List, "{why:?}");
                pair.fate
            };
            let indexable = can_be_indexed(&extra);
            let fate = compared(&without, &with, |diff| look(diff, Which::First));
            let expected = [Fate::OtherUnknown, Fate::Step(Step::Appeared)];
            assert_eq!(fate, expected[usize::from(indexable)], "{why:?}");
            let fate = compared(&with, &without, |diff| look(diff, Which::Second));
            let expected = [Fate::OtherUnknown, Fate::Step(Step::NotReached)];
            assert_eq!(fate, expected[usize::from(indexable)], "{why:?}");
        }
    }

    #[test]
    fn a_url_that_only_one_looked_at_although_both_have_it() {
        // The one that obeys robots.txt knows its address, and nothing else.
        let mut free = site(vec![untitled("/u")]);
        free.settings.respect_robots = false;
        let obedient = site(vec![blocked("/u")]);
        compared(&free, &obedient, |diff| {
            assert_eq!(fates(diff), [("/u".into(), Fate::Step(Step::NotReached))]);
            assert_eq!(diff.verdict, Verdict::Same);
        });
        assert_eq!(
            doubts(&free, &obedient, "missing-title"),
            [("respect_robots", Which::First)]
        );
        // And when both obey, robots.txt is what changed.
        let open = site(vec![page("/u")]);
        assert_eq!(
            fate_of(&open, &obedient),
            [("/u".into(), Fate::Step(Step::Blocked))]
        );

        let blog = "https://blog.a.com/";
        let mut narrow = site(vec![external(blog, 200)]);
        narrow.settings.check_external = true;
        let mut wide = site(vec![good(blog)]);
        wide.settings.check_external = true;
        wide.settings.include_subdomains = true;
        assert_eq!(
            fate_of(&narrow, &wide),
            [(blog.into(), Fate::Step(Step::Appeared))]
        );
    }

    #[test]
    fn a_cut_crawl_says_nothing_of_what_it_did_not_reach() {
        let same = "The same title for the two of them";
        let whole = site(vec![titled("/a", same), titled("/b", same), untitled("/c")]);
        let mut cut = site(vec![titled("/a", same), untitled("/d")]);
        (cut.truncated, cut.settings.max_pages) = (true, 3);
        compared(&whole, &cut, |diff| {
            use Outcome::*;
            let cut = |doubt| NotCompared(doubt, Which::First);
            // /a is in both, but not the other one with its title.
            assert_eq!(
                outcome(diff, "duplicate-title"),
                [cut(Doubt::Partial), cut(Doubt::Unseen(Unseen::Cut))]
            );
            // What it did look at still counts.
            assert_eq!(
                outcome(diff, "missing-title"),
                [cut(Doubt::Unseen(Unseen::Cut)), New]
            );
            let limit = Some(3);
            let which = Which::Second;
            assert_eq!(diff.differences[0], Difference::Cut { which, limit });
            assert_eq!(diff.counts.lost, 0);
        });
    }

    #[test]
    fn a_problem_that_goes_through_a_url_only_one_reached() {
        let pointing = but("/a", |page| {
            page.html.as_mut().unwrap().canonical = Some("https://b.com/".into());
        });
        let mut with = site(vec![pointing.clone(), external("https://b.com/", 404)]);
        with.settings.check_external = true;
        let without = site(vec![pointing]);
        assert_eq!(
            doubts(&without, &with, "canonical-broken"),
            [("check_external", Which::Second)]
        );
    }

    #[test]
    fn files_that_only_one_asked_for() {
        let script = Page {
            size_bytes: Some(90_000),
            loaded: Some(Loaded {
                kind: crate::model::LoadKind::Script,
                pages: 1,
                example: at("/"),
                stylesheet: None,
            }),
            ..status(&at("/app.js"), 200)
        };
        // The example is in both, linked by a page, so only the group tells.
        let with = site(vec![script.clone()]);
        let mut without = site(vec![Page {
            loaded: None,
            ..script
        }]);
        without.settings.check_resources = false;
        assert_eq!(
            doubts(&without, &with, "no-compression"),
            [("whole_site", Which::Second)]
        );
    }

    #[test]
    fn a_sitemap_that_could_not_be_read() {
        let file = |status| SitemapFile {
            url: at("/more.xml"),
            status: Some(status),
            is_index: false,
            entries: 0,
            error: None,
        };
        let crawl_with = |status, listed| {
            let page = but("/a", |page| page.in_sitemap = listed);
            let mut crawl = site(vec![page]);
            crawl.sitemaps.push(file(status));
            crawl
        };
        let (good, failed) = (crawl_with(200, true), crawl_with(503, false));
        assert_eq!(
            doubts(&good, &failed, "not-in-sitemap"),
            [("whole_site", Which::Second)]
        );
        // One that is not there any more is a change of the site.
        assert_eq!(
            outcomes(&good, &crawl_with(404, false), "not-in-sitemap"),
            [Outcome::New]
        );
    }

    #[test]
    fn the_first_version_did_not_look_at_everything() {
        let header = but("/a", |page| {
            page.html.as_mut().unwrap().canonical = None;
            page.canonical_header = vec![at("/")];
        });
        let before = but("/a", |page| page.html.as_mut().unwrap().canonical = None);
        let (was, now) = (site(vec![before]), site(vec![header, untitled("/b")]));
        let (issues_was, issues_now) = (analyze(&was), analyze(&now));
        let mut old = Saved::new(&was, &issues_was);
        old.format = 0;
        let (old, now) = (Side::new(old), Side::new(Saved::new(&now, &issues_now)));
        let diff = compare(&old, &now).unwrap();
        adds_up(&diff);
        assert_eq!(
            fates(&diff),
            [
                ("/a".into(), Fate::Step(Step::OutUnknown)),
                ("/b".into(), Fate::Step(Step::Added)),
            ]
        );
        assert_eq!(diff.pairs[1].changed, []);
        assert!(diff.differences.contains(&Difference::Version {
            which: Which::First,
            pages: 1
        }));
        assert_eq!(diff.counts.lost, 0);
        assert_eq!(outcome(&diff, "missing-title"), [Outcome::New]);
    }

    #[test]
    fn a_file_of_the_first_version_against_now() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/files/crawl-0.1.0.json");
        let read = || Side::new(saved::read(path.as_ref()).unwrap());
        let (was, same) = (read(), read());
        let diff = compare(&was, &same).unwrap();
        adds_up(&diff);
        assert_eq!(diff.verdict, Verdict::Same);
        assert_eq!(diff.differences, []);
        // The same pages, as this version writes them down.
        let mut now = read();
        now.saved.format = saved::FORMAT;
        now.saved.rules = Saved::new(now.crawl(), &[]).rules;
        let diff = compare(&was, &now).unwrap();
        adds_up(&diff);
        assert_eq!(fates(&diff), []);
        let mut kinds = diff.differences.iter();
        assert!(kinds.any(|d| matches!(d, Difference::Rules { .. })));
        assert!(kinds.any(|d| matches!(d, Difference::Revisions { count: 12.. })));
    }

    #[test]
    fn two_sites_are_not_compared() {
        for (a, b, same) in [
            ("https://a.com/", "https://a.com/", true),
            ("http://a.com/", "https://www.a.com/es/", true),
            ("https://a.com/", "https://b.com/", false),
            ("https://a.com/", "https://blog.a.com/", false),
            ("http://localhost:1/", "http://localhost:2/", false),
        ] {
            assert_eq!(check_same_site(a, b).is_ok(), same, "{a} {b}");
        }
        let (was, mut now) = (site(vec![]), site(vec![]));
        now.seed = "https://b.com/".into();
        let (was, now) = (
            Side::new(Saved::new(&was, &[])),
            Side::new(Saved::new(&now, &[])),
        );
        let problem = compare(&was, &now).unwrap_err().to_string();
        assert!(
            problem.starts_with("they are crawls of two different sites, https://a.com/ and"),
            "{problem}"
        );
    }

    #[test]
    fn two_crawls_in_the_wrong_order() {
        let noon = "2026-12-27T12:00:00+01:00";
        for (was, now, wrong) in [
            (noon, "2026-12-27T12:00:01+01:00", false),
            ("2026-12-27T12:00:01+01:00", noon, true),
            (noon, noon, false),
            // The same instant, and one hour after and before, in other zones.
            (noon, "2026-12-27T11:00:00Z", false),
            (noon, "2026-12-27T07:00:00-05:00", false),
            (noon, "2026-12-27T15:00:00+05:00", true),
            // It is not known.
            ("later", "2026-12-27T11:00:00Z", false),
            (noon, "", false),
        ] {
            let (mut first, mut second) = (site(vec![page("/a")]), site(vec![]));
            first.started = was.into();
            second.started = now.into();
            compared(&first, &second, |diff| {
                let told = diff.differences.contains(&Difference::Order);
                assert_eq!(told, wrong, "{was} {now}");
                // It does not change what is compared, nor how.
                assert!(diff.looked_alike());
                assert_eq!(diff.verdict, Verdict::Worse);
            });
        }
    }

    #[test]
    fn a_change_of_version_is_not_a_change_of_user_agent() {
        let (mut was, mut now) = (site(vec![]), site(vec![]));
        was.settings.user_agent = format!("{NAME}/0.0.1 (+https://example.com)");
        compared(&was, &now, |diff| assert_eq!(diff.differences, []));
        now.settings.user_agent = "Mozilla/5.0".into();
        compared(&was, &now, |diff| assert_eq!(diff.differences.len(), 1));
    }

    #[test]
    fn the_same_crawls_give_the_same_result() {
        let same = "The same title for the two of them";
        let was = site(vec![titled("/a", same), untitled("/b"), noindex("/c")]);
        let mut now = site(vec![untitled("/z"), titled("/b", same), titled("/a", same)]);
        let text = |was: &CrawlResult, now: &CrawlResult| {
            compared(was, now, |diff| {
                format!(
                    "{:?} {:?} {:?}",
                    diff.problems, diff.pairs, diff.differences
                )
            })
        };
        let first = text(&was, &now);
        assert_eq!(first, text(&was, &now));
        // Nor does the order in which the pages were crawled matter.
        now.pages.reverse();
        assert_eq!(first, text(&was, &now));
    }

    #[test]
    fn a_rule_of_a_later_version() {
        let (was, mut now) = (site(vec![]), site(vec![]));
        let mut issues = analyze(&site(vec![untitled("/")]));
        issues.truncate(1);
        issues[0].code = "from-the-future".into();
        let mut later = Saved::new(&now, &issues);
        later.rules.run.insert("from-the-future".into(), 1);
        let was = Side::new(Saved::new(&was, &[]));
        let later = Side::new(later);
        let diff = compare(&was, &later).unwrap();
        assert_eq!(
            outcome(&diff, "from-the-future"),
            [Outcome::NotCompared(Doubt::Rule, Which::Second)]
        );
        now.pages.clear();
    }

    #[test]
    fn who_links_to_each_url() {
        let (a, b, c) = (at("/a"), at("/b"), at("/c"));
        let edges = vec![link(&a, &c), link(&a, &c), link(&b, &c), link(&c, &c)];
        let crawl = crawl(vec![], edges);
        let side = Side::new(Saved::new(&crawl, &[]));
        assert_eq!(side.linked_from, HashMap::from([(c, 2)]));
    }
}
