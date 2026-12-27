//! What a page is told while it is open: one message per line, as JSON.
//!
//! There is one task for each page, that looks at how things are, sends it and
//! waits until it has been taken. A page that is slow gets fewer and larger
//! messages, and one that does not read at all is let go. The crawl knows
//! nothing of it.

use std::io;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bytes::Bytes;
use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::App;
use super::reply::{Piped, Reply, with_body};

/// Rows in one message.
const ROWS_MAX: usize = 500;

/// How often things are done.
#[derive(Debug, Clone, Copy)]
pub struct Pace {
    /// Between two messages, when it is up to date.
    pub rest: Duration,
    /// Without news, a sign of life.
    pub beat: Duration,
    /// A browser has six connections for each address, whatever the pages that
    /// are open. Each one gives up its own now and then, for another to have
    /// its turn, and comes back.
    pub turn: Duration,
    /// One that does not take what it is sent is let go.
    pub patience: Duration,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            rest: Duration::from_millis(200),
            beat: Duration::from_secs(5),
            turn: Duration::from_secs(60),
            patience: Duration::from_secs(30),
        }
    }
}

/// `from` is how many rows of the crawl `job` the page already has.
pub fn open(app: Arc<App>, job: Option<String>, from: usize) -> Reply {
    let (to, body) = mpsc::channel(1);
    let line = Line {
        to,
        patience: app.pace.patience,
    };
    tokio::spawn(async move {
        // An error is a page that has gone.
        let _ = follow(app, line, job, from).await;
    });
    with_body(Piped(body), "application/x-ndjson")
}

struct Line {
    to: mpsc::Sender<io::Result<Bytes>>,
    patience: Duration,
}

struct Gone;

impl Line {
    async fn text(&self, text: String) -> Result<(), Gone> {
        let sent = tokio::time::timeout(self.patience, self.to.send(Ok(text.into())));
        match sent.await {
            Ok(Ok(())) => Ok(()),
            _ => Err(Gone),
        }
    }

    async fn message(&self, message: &Value) -> Result<(), Gone> {
        self.text(format!("{message}\n")).await
    }
}

async fn follow(app: Arc<App>, line: Line, asked: Option<String>, from: usize) -> Result<(), Gone> {
    let pace = app.pace;
    let mut bell = app.bell.subscribe();
    let end = Instant::now() + pace.turn;
    let mut first = true;
    let mut following: Option<String> = None;
    let mut sent = 0;
    let mut told = Value::Null;
    let mut has_ended = false;
    let mut crawls = app.crawls_version();
    loop {
        // What rings from here on is for the next time round.
        bell.mark_unchanged();
        let job = app.job();
        let id = job.as_ref().map(|job| job.id.clone());
        if first || id != following {
            let rows = job.as_ref().map_or(0, |job| job.now().rows);
            sent = if id.is_some() && id == asked {
                from.min(rows)
            } else {
                0
            };
            let about = job.as_ref().map(|job| {
                let mut about = job.told.clone();
                about["id"] = json!(job.id);
                about["started"] = json!(job.started);
                about["from"] = json!(sent);
                about
            });
            crawls = app.crawls_version();
            let now = json!({"type": "now", "crawls": crawls, "job": about});
            line.message(&now).await?;
            (first, following) = (false, id);
            (told, has_ended) = (Value::Null, false);
        }
        let mut is_behind = false;
        if let Some(job) = &job {
            // Before the rows: what it counts is there, or comes next.
            let now = job.now();
            let (to, rows) = job.rows(sent, ROWS_MAX);
            if to > sent {
                let text = format!("{{\"type\":\"urls\",\"from\":{sent},\"rows\":[{rows}]}}\n");
                line.text(text).await?;
                sent = to;
            }
            is_behind = sent < now.rows;
            if now.told != told {
                told = now.told;
                let mut message = told.clone();
                message["type"] = json!("progress");
                line.message(&message).await?;
            }
            if let (Some(outcome), false, false) = (now.outcome, is_behind, has_ended) {
                has_ended = true;
                line.message(&json!({"type": "ended", "outcome": outcome}))
                    .await?;
            }
        }
        if crawls != app.crawls_version() {
            crawls = app.crawls_version();
            line.message(&json!({"type": "crawls", "crawls": crawls}))
                .await?;
        }
        if app.is_closing() {
            return line.message(&json!({"type": "closing"})).await;
        }
        if is_behind {
            continue;
        }
        if Instant::now() >= end {
            return line.message(&json!({"type": "again"})).await;
        }
        // If the page goes away there is no need to wait to know it.
        tokio::select! {
            () = tokio::time::sleep(pace.rest) => {}
            () = line.to.closed() => return Err(Gone),
        }
        let is_running = job.is_some_and(|job| job.is_running());
        // The seconds go on, also when nothing answers.
        let wait = if is_running {
            pace.beat.min(Duration::from_secs(1))
        } else {
            pace.beat
        };
        tokio::select! {
            _ = bell.changed() => {}
            () = tokio::time::sleep(wait) => {
                if !is_running {
                    line.message(&json!({"type": "beat"})).await?;
                }
            }
            () = line.to.closed() => return Err(Gone),
        }
    }
}
