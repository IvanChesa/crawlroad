//! A crawl that is running, or the last one that ran.
//!
//! The crawl writes down here what happens, and never waits for anybody. The
//! pages that follow it read at their own pace ([`super::stream`]): each one
//! knows how far it has got, and nothing is kept for it.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use serde_json::{Value, json};
use tokio::sync::watch;

use super::reply::Refusal;
use super::secret::Secret;
use crate::config::{Config, Mode};
use crate::crawler::{self, Phase, Progress};
use crate::detail::{Cause, failure};
use crate::explanations::Lang;
use crate::kept::Kept;
use crate::model::{CrawlResult, Page};
use crate::saved::Saved;

/// Titles are cut here: what is live is a table, not the crawl.
const TITLE_MAX: usize = 200;

pub struct Job {
    pub id: String,
    /// What was asked for: see [`super::options::told`].
    pub told: Value,
    pub started: String,
    began: Instant,
    state: Mutex<State>,
    order: watch::Sender<Option<Stop>>,
    /// Somebody has to look again.
    bell: Arc<watch::Sender<u64>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    Keep,
    ThrowAway,
}

struct State {
    rows: Rows,
    phase: &'static str,
    done: usize,
    queued: usize,
    broken: usize,
    redirects: usize,
    blocked: usize,
    seconds: Option<f64>,
    outcome: Option<Value>,
}

/// The answers as JSON, one after another, and where each one ends.
#[derive(Default)]
struct Rows {
    text: String,
    ends: Vec<usize>,
}

impl Rows {
    fn push(&mut self, row: &Value) {
        self.text.push_str(&row.to_string());
        self.ends.push(self.text.len());
    }

    /// From the one in the position `from`, up to `most`, with commas.
    fn slice(&self, from: usize, most: usize) -> (usize, String) {
        let to = self.ends.len().min(from.saturating_add(most));
        let mut text = String::new();
        for i in from..to {
            let start = if i == 0 { 0 } else { self.ends[i - 1] };
            if i > from {
                text.push(',');
            }
            text.push_str(&self.text[start..self.ends[i]]);
        }
        (to.max(from), text)
    }
}

/// How a crawl is going, to be told.
#[derive(Debug, Clone, PartialEq)]
pub struct Now {
    pub rows: usize,
    pub told: Value,
    pub outcome: Option<Value>,
}

impl Job {
    pub fn new(cfg: &Config, bell: Arc<watch::Sender<u64>>) -> Self {
        let started = chrono::Local::now();
        Self {
            // It is not a secret, but it cannot be the one of another day.
            id: Secret::new().told()[..12].to_string(),
            told: super::options::told(cfg),
            started: started.to_rfc3339_opts(chrono::SecondsFormat::Secs, false),
            began: Instant::now(),
            state: Mutex::new(State {
                rows: Rows::default(),
                phase: "start",
                done: 0,
                queued: 0,
                broken: 0,
                redirects: 0,
                blocked: 0,
                seconds: None,
                outcome: None,
            }),
            order: watch::Sender::new(None),
            bell,
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change<T>(&self, change: impl FnOnce(&mut State) -> T) -> T {
        let changed = change(&mut self.state());
        ring(&self.bell);
        changed
    }

    pub fn is_running(&self) -> bool {
        self.state().outcome.is_none()
    }

    /// Ask it to stop. What was asked for first is not changed, except to throw
    /// away what was going to be kept. `false` if it had ended.
    pub fn stop(&self, how: Stop) -> bool {
        if !self.is_running() {
            return false;
        }
        self.order.send_if_modified(|order| {
            let is_new = order.is_none() || how == Stop::ThrowAway;
            if is_new {
                *order = Some(how);
            }
            is_new
        });
        ring(&self.bell);
        true
    }

    pub fn now(&self) -> Now {
        let state = self.state();
        let seconds = state.seconds;
        let seconds = seconds.unwrap_or_else(|| self.began.elapsed().as_secs_f64());
        Now {
            rows: state.rows.ends.len(),
            told: json!({
                "phase": state.phase,
                "stopping": self.order.borrow().is_some() && state.outcome.is_none(),
                "done": state.done,
                "queued": state.queued,
                "broken": state.broken,
                "redirects": state.redirects,
                "blocked": state.blocked,
                "seconds": (seconds * 10.0).round() / 10.0,
            }),
            outcome: state.outcome.clone(),
        }
    }

    pub fn rows(&self, from: usize, most: usize) -> (usize, String) {
        self.state().rows.slice(from, most)
    }

    /// Crawl, keep it and say how it went.
    pub async fn run(self: Arc<Self>, cfg: Config, kept: Arc<Kept>) {
        let job = self.clone();
        // On its own, so that if it breaks there is still somebody to say so.
        let work = tokio::spawn(async move { job.work(cfg, kept).await });
        let outcome = work.await.unwrap_or_else(|_| {
            let error = Refusal::failed("the crawl broke: it is a mistake of the program");
            Err(error)
        });
        let outcome =
            outcome.unwrap_or_else(|error| json!({"kind": "failed", "error": error.into_json()}));
        let seconds = self.began.elapsed().as_secs_f64();
        self.change(|state| {
            state.phase = "end";
            state.queued = 0;
            state.seconds = Some(seconds);
            state.outcome = Some(outcome);
        });
    }

    async fn work(&self, cfg: Config, kept: Arc<Kept>) -> Result<Value, Refusal> {
        let mode = cfg.mode;
        let mut order = self.order.subscribe();
        let stop = async move {
            let _ = order.wait_for(|order| *order == Some(Stop::Keep)).await;
        };
        // Without anything read there is nothing to keep, and the crawl does
        // not look at `stop` while it reads robots.txt and the sitemaps.
        let mut order = self.order.subscribe();
        let give_up = async {
            let is_over = |order: &Option<Stop>| match order {
                Some(Stop::ThrowAway) => true,
                Some(Stop::Keep) => self.state().done == 0,
                None => false,
            };
            let _ = order.wait_for(is_over).await;
        };
        let mut places: HashMap<String, usize> = HashMap::new();
        let on_progress = |progress: Progress| {
            let row = live_row(&progress, &places);
            places.insert(progress.page.url.clone(), places.len());
            self.write_down(&progress, &row);
        };
        let crawl = tokio::select! {
            biased;
            () = give_up => return Ok(thrown_away()),
            crawl = crawler::crawl(cfg, stop, on_progress) => crawl,
        };
        let crawl = crawl.map_err(|error| Refusal::failed(format!("{error:#}")))?;
        if crawl.interrupted && !crawl.pages.iter().any(was_answered) {
            return Ok(thrown_away());
        }
        if let Some(why) = shut(&crawl, mode) {
            return Ok(why);
        }

        self.change(|state| {
            state.phase = "checks";
            state.queued = 0;
        });
        let order = self.order.subscribe();
        let checked = tokio::task::spawn_blocking(move || {
            let issues = crate::checks::analyze(&crawl);
            if *order.borrow() == Some(Stop::ThrowAway) {
                return Ok(None);
            }
            kept.keep(&Saved::new(&crawl, &issues)).map(Some)
        });
        let id = checked.await.map_err(Refusal::failed)?;
        Ok(match id.map_err(Refusal::failed)? {
            Some(id) => json!({"kind": "kept", "crawl": id}),
            None => thrown_away(),
        })
    }

    fn write_down(&self, progress: &Progress, row: &Value) {
        let page = progress.page;
        self.change(|state| {
            state.rows.push(row);
            state.done = progress.done;
            state.queued = progress.queued;
            state.phase = match progress.phase {
                Phase::Pages => "pages",
                Phase::Unlinked => "unlinked",
                Phase::Resources => "resources",
            };
            if page.blocked_by_robots {
                state.blocked += 1;
            } else {
                match page.status {
                    None | Some(400..) => state.broken += 1,
                    Some(300..=399) => state.redirects += 1,
                    Some(_) => {}
                }
            }
        });
    }
}

pub fn ring(bell: &watch::Sender<u64>) {
    bell.send_modify(|times| *times = times.wrapping_add(1));
}

fn thrown_away() -> Value {
    json!({"kind": "thrown_away"})
}

fn was_answered(page: &Page) -> bool {
    page.status.is_some()
}

/// The keys are the ones of the data of a crawl. What says nothing is left out.
fn live_row(progress: &Progress, places: &HashMap<String, usize>) -> Value {
    let page = progress.page;
    let mut row = json!({"u": page.url});
    let mut add = |name: &str, value: Option<Value>| {
        if let Some(value) = value {
            row[name] = value;
        }
    };
    let title = page.html.as_ref().and_then(|html| html.title.as_deref());
    let title = title.map(|title| title.chars().take(TITLE_MAX).collect::<String>());
    let kind = page.content_type.as_deref();
    let kind = kind.map(|kind| kind.split(';').next().unwrap_or_default().trim());
    let from = progress.found_on.and_then(|url| places.get(url));
    add("s", page.status.map(Value::from));
    add("e", page.error.as_deref().map(in_both));
    add("x", (!page.internal).then_some(json!(true)));
    add("rb", page.blocked_by_robots.then_some(json!(true)));
    add("ct", kind.map(Value::from));
    add("r", page.redirect_to.as_deref().map(Value::from));
    add("d", page.depth.map(Value::from));
    add("ms", page.response_ms.map(Value::from));
    add("b", page.size_bytes.map(Value::from));
    add("t", title.map(Value::from));
    add("by", from.map(|&from| json!(from)));
    row
}

/// Why a request failed, in every language.
fn in_both(error: &str) -> Value {
    json!({"en": failure(error, Lang::En), "es": failure(error, Lang::Es)})
}

/// A site that did not let the crawl in. That attempt is not kept: there is
/// nothing in it but the reason, which is what is told.
fn shut(crawl: &CrawlResult, mode: Mode) -> Option<Value> {
    let mut own = crawl.pages.iter().filter(|page| page.internal);
    let is_open = match mode {
        Mode::Site => own.any(|page| page.html.is_some()),
        // To know which ones do not answer is what a list is for.
        Mode::List | Mode::Sitemap => own.any(was_answered),
    };
    if is_open {
        return None;
    }
    let at = |url: &str| crawl.pages.iter().find(|page| page.url == url);
    let mut page = at(&crawl.seed).or(crawl.pages.first())?;
    // Where it leads. Redirects can go round.
    for _ in 0..20 {
        match page.redirect_to.as_deref().and_then(at) {
            Some(next) => page = next,
            None => break,
        }
    }
    let why = if page.blocked_by_robots {
        "robots"
    } else if let Some(error) = &page.error {
        match Cause::of(error) {
            Some(Cause::NoSuchDomain) => "no_such_domain",
            Some(Cause::Refused) => "refused",
            Some(Cause::TimedOut) => "timed_out",
            Some(Cause::Reset | Cause::Closed) => "cut",
            Some(
                Cause::CertificateExpired
                | Cause::CertificateNotTrusted
                | Cause::CertificateOfAnother
                | Cause::CertificateNotValid,
            ) => "certificate",
            None => "no_answer",
        }
    } else if page.redirect_to.is_some() {
        "elsewhere"
    } else if page.status == Some(200) {
        "not_a_page"
    } else {
        "status"
    };
    Some(json!({
        "kind": "shut",
        "why": why,
        "url": page.url,
        "status": page.status,
        "to": page.redirect_to,
        "error": page.error.as_deref().map(in_both),
    }))
}
