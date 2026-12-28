//! What comes out of a kept crawl: its data for the application, and its files.

use std::io::{self, Write};
use std::sync::Arc;

use hyper::header::{CONTENT_DISPOSITION, CONTENT_SECURITY_POLICY, HeaderValue};
use tokio::sync::{OwnedSemaphorePermit, oneshot};

use super::App;
use super::guard::FILE_POLICY;
use super::links::{Link, What};
use super::reply::{Pipe, Refusal, Reply, with_body};
use crate::diff::{self, Diff, Side};
use crate::explanations::Lang;
use crate::kept::{Listing, Problem};
use crate::report::{self, changes};

pub fn refusal(problem: Problem) -> Refusal {
    match problem {
        Problem::NotFound => Refusal::new("no_crawl"),
        Problem::Unreadable(why) => {
            Refusal::new("unreadable").with("detail", format!("{:#}", why.root_cause()))
        }
        Problem::AlreadyKept(id) => Refusal::new("already_kept").with("crawl", id),
        Problem::UnknownRule(_) => Refusal::of("unknown_rule", "looked_at"),
        Problem::NotRecycled(why) => {
            Refusal::new("not_recycled").with("detail", format!("{:#}", why.root_cause()))
        }
        Problem::Failed(why) => Refusal::failed(format!("{why:#}")),
    }
}

/// The crawl to compare `id` with: `since`, or else the one before it.
pub fn since(listing: &Listing, id: &str, since: Option<String>) -> Result<String, Refusal> {
    let crawl = listing.get(id).ok_or(Refusal::new("no_crawl"))?;
    let since = since.or(crawl.previous.clone());
    let since = since.ok_or(Refusal::new("nothing_before"))?;
    let other = listing.get(&since).ok_or(Refusal::new("no_crawl"))?;
    if other.site == crawl.site {
        Ok(since)
    } else {
        Err(Refusal::new("other_site"))
    }
}

/// The crawl as its report has it.
pub async fn data(app: Arc<App>, id: String, lang: Lang) -> Result<Reply, Refusal> {
    let write = move |app: &App, start: Start, mut out: Pipe| {
        let Some(saved) = start.with(app.kept.read(&id).map_err(refusal)) else {
            return;
        };
        let written = report::write_data(&mut out, &saved, lang);
        out.finish(written.map_err(Into::into));
    };
    making(app, "application/json", write).await
}

/// Two crawls compared, as the report of changes has it.
pub async fn changes(
    app: Arc<App>,
    id: String,
    since: String,
    lang: Lang,
) -> Result<Reply, Refusal> {
    let write = move |app: &App, start: Start, mut out: Pipe| {
        compared(app, &since, &id, start, |diff| {
            let written = changes::write_data(&mut out, diff, lang);
            out.finish(written.map_err(Into::into));
        });
    };
    making(app, "application/json", write).await
}

/// One of the files, for the browser to show it or to save it.
pub async fn file(app: Arc<App>, link: Link, save: bool) -> Result<Reply, Refusal> {
    let what = link.what;
    let kind = match what {
        _ if what.is_page() => "text/html; charset=utf-8",
        What::Of(report::File::Crawl) => "application/json",
        What::Sitemap => "application/xml; charset=utf-8",
        _ => "text/csv; charset=utf-8",
    };
    let how = if what.is_page() && !save {
        "inline"
    } else {
        "attachment"
    };
    let how = format!("{how}; filename=\"{}\"", link.name);

    let write = move |app: &App, start: Start, mut out: Pipe| match (what, &link.since) {
        (What::Of(file), _) => {
            let Some(saved) = start.with(app.kept.read(&link.crawl).map_err(refusal)) else {
                return;
            };
            let written = file.write(&mut out, &saved, link.lang);
            out.finish(written);
        }
        (What::Sitemap, _) => {
            let saved = app.kept.read(&link.crawl).map_err(refusal);
            let text = saved.and_then(|saved| {
                let text = report::sitemap(&saved.crawl);
                text.map_err(|why| Refusal::new("no_sitemap").with("detail", format!("{why:#}")))
            });
            if let Some(text) = start.with(text) {
                let written = out.write_all(text.as_bytes());
                out.finish(written.map_err(Into::into));
            }
        }
        (_, Some(since)) => compared(app, since, &link.crawl, start, |diff| {
            let written = if what == What::ChangesPage {
                changes::write_page(&mut out, diff, link.lang).map_err(Into::into)
            } else {
                changes::write_table(&mut out, diff)
            };
            out.finish(written);
        }),
        (_, None) => start.refuse(Refusal::new("nothing_before")),
    };
    let mut reply = making(app, kind, write).await?;
    let headers = reply.headers_mut();
    let how = HeaderValue::try_from(how).map_err(Refusal::failed)?;
    headers.insert(CONTENT_DISPOSITION, how);
    headers.insert(
        CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(FILE_POLICY),
    );
    Ok(reply)
}

/// `write` is called with what has changed, unless they cannot be compared.
fn compared(app: &App, was: &str, now: &str, start: Start, write: impl FnOnce(&Diff)) {
    let read = |id| app.kept.read(id).map(Side::new).map_err(refusal);
    let both = read(was).and_then(|was| Ok((was, read(now)?)));
    let (was, now) = match both {
        Ok(both) => both,
        Err(refused) => return start.refuse(refused),
    };
    let diff = diff::compare(&was, &now);
    if let Some(diff) = start.with(diff.map_err(|_| Refusal::new("other_site"))) {
        write(&diff);
    }
}

/// Where a thread says that it could begin, or why not, before it writes.
///
/// Reading is what takes the most memory, so it is one at a time. The turn is
/// given back then: a download that somebody has paused keeps nobody waiting.
struct Start {
    told: oneshot::Sender<Result<(), Refusal>>,
    _turn: OwnedSemaphorePermit,
}

impl Start {
    fn refuse(self, refused: Refusal) {
        self.with::<()>(Err(refused));
    }

    fn with<T>(self, result: Result<T, Refusal>) -> Option<T> {
        let (told, value) = match result {
            Ok(value) => (Ok(()), Some(value)),
            Err(refused) => (Err(refused), None),
        };
        // If nobody is waiting, there is nobody to write it for.
        self.told.send(told).ok().and(value)
    }
}

/// An answer that a thread makes while it is sent.
async fn making(
    app: Arc<App>,
    kind: &'static str,
    write: impl FnOnce(&App, Start, Pipe) + Send + 'static,
) -> Result<Reply, Refusal> {
    let turn = app.heavy.clone().acquire_owned().await;
    let turn = turn.map_err(Refusal::failed)?;
    let (pipe, body) = Pipe::new();
    let (told, started) = oneshot::channel();
    let start = Start { told, _turn: turn };
    tokio::task::spawn_blocking(move || write(&app, start, pipe));
    match started.await {
        Ok(Ok(())) => Ok(with_body(body, kind)),
        Ok(Err(refused)) => Err(refused),
        Err(_) => Err(Refusal::failed(io::Error::other("the crawl was not read"))),
    }
}
