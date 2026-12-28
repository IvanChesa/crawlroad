//! Every address, and what is done in it. `docs/API.md` tells it.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use http_body_util::BodyExt;
use hyper::body::Incoming;
use hyper::header::{CONTENT_LENGTH, HeaderMap};
use hyper::http::request::Parts;
use hyper::{Method, Request};
use serde_json::{Value, json};

use super::job::Stop;
use super::links::{Link, What};
use super::options::{self, AT_ONCE_MAX, Fields};
use super::reply::{Refusal, Reply, json as reply_json, whole, wrong_method};
use super::secret::Refused;
use super::{App, files, guard, stream};
use crate::config::Mode;
use crate::config_file::CONFIG_FILE;
use crate::explanations::Lang;
use crate::kept::{Brief, Crawl, Edit, Listing, NOTE_MAX, Way};

/// The options of a crawl, with a list of many URLs.
const JSON_MAX: usize = 32 << 20;
/// A crawl that is added. It is in the memory while it is read.
const CRAWL_MAX: usize = 1 << 30;
/// The URLs of one sitemap.
const SITEMAP_MAX: usize = 50_000;
/// Without a single byte of what is being sent.
const SILENCE: Duration = Duration::from_secs(30);

const PAGE: &str = include_str!("page/index.html");
const HTML: &str = "text/html; charset=utf-8";
const TEXT: &str = "text/plain; charset=utf-8";
const FONT: &str = "font/woff2";

/// The files of the application, as `npm run build` leaves them (see
/// `app/README.md`), and the typefaces, that are the ones of the report.
const FILES: &[(&str, &str, &[u8])] = &[
    (
        "main.js",
        "text/javascript; charset=utf-8",
        include_bytes!("page/main.js"),
    ),
    (
        "styles.css",
        "text/css; charset=utf-8",
        include_bytes!("page/styles.css"),
    ),
    ("licences.txt", TEXT, include_bytes!("page/licences.txt")),
    (
        "fonts/Barlow-Medium.woff2",
        FONT,
        include_bytes!("../report/assets/fonts/Barlow-Medium.latin.woff2"),
    ),
    (
        "fonts/Barlow-SemiBold.woff2",
        FONT,
        include_bytes!("../report/assets/fonts/Barlow-SemiBold.latin.woff2"),
    ),
    (
        "fonts/BarlowCondensed-Bold.woff2",
        FONT,
        include_bytes!("../report/assets/fonts/BarlowCondensed-Bold.latin.woff2"),
    ),
    (
        "fonts/OFL.txt",
        TEXT,
        include_bytes!("../report/assets/fonts/OFL.txt"),
    ),
];

pub async fn answer(app: Arc<App>, request: Request<Incoming>) -> Reply {
    let (parts, body) = request.into_parts();
    let mut reply = match guard::check(&app, &parts) {
        Ok(()) => route(app, parts, body).await,
        Err(refused) if parts.uri.path().starts_with("/files/") => refused.into_text(),
        Err(refused) => refused.into_reply(),
    };
    guard::seal(&mut reply);
    reply
}

async fn route(app: Arc<App>, parts: Parts, body: Incoming) -> Reply {
    let path = parts.uri.path().to_string();
    let steps: Vec<&str> = path.split('/').skip(1).collect();
    let allowed = match steps[..] {
        ["api", "about" | "stream"] => "GET",
        ["api", "crawls"] => "GET, POST",
        ["api", "crawls", _] => "PATCH, DELETE",
        ["api", "crawls", _, "data" | "changes"] => "GET",
        [
            "api",
            "enter" | "ticket" | "check" | "job" | "files" | "open-folder" | "quit",
        ] => "POST",
        ["api", "job", "stop"] => "POST",
        ["api", ..] => return Refusal::new("not_found").into_reply(),
        _ => "GET",
    };
    if !allowed.split(", ").any(|m| m == parts.method.as_str()) {
        return wrong_method(allowed);
    }
    let done = match steps[..] {
        ["api", ..] => api(app, &steps, parts, body).await,
        ["files", ref rest @ ..] => {
            return match file(app, rest, parts.uri.query()).await {
                Ok(reply) => reply,
                // Nobody but the browser reads this answer.
                Err(refused) => refused.into_text(),
            };
        }
        _ => match FILES.iter().find(|(name, ..)| *name == steps.join("/")) {
            Some((_, kind, bytes)) => Ok(whole(*bytes, kind)),
            // A file that is not there is not a page.
            None if steps.last().is_some_and(|last| last.contains('.')) => {
                Err(Refusal::new("not_found"))
            }
            // The addresses of the application are its own business.
            None => Ok(whole(PAGE, HTML)),
        },
    };
    done.unwrap_or_else(Refusal::into_reply)
}

async fn api(
    app: Arc<App>,
    steps: &[&str],
    parts: Parts,
    body: Incoming,
) -> Result<Reply, Refusal> {
    let headers = &parts.headers;
    let query = Query::new(parts.uri.query());
    let is_get = parts.method == Method::GET;
    match steps[1..] {
        ["about"] => Ok(reply_json(&about(&app))),
        ["stream"] => {
            let from = query.get("from").unwrap_or_default();
            let from = if from.is_empty() { Ok(0) } else { from.parse() };
            let from = from.map_err(|_| Refusal::of("bad_value", "from"))?;
            Ok(stream::open(app, query.get("job"), from))
        }

        ["crawls"] if is_get => {
            let listing = app.listing().await?;
            Ok(reply_json(&crawls(&app, &listing)))
        }
        ["crawls"] => {
            guard::check_type(headers, "application/octet-stream")?;
            let bytes = read(body, headers, CRAWL_MAX).await?;
            let turn = app.heavy.acquire().await.map_err(Refusal::failed)?;
            let id = app.with_kept(move |kept| kept.add(&bytes)).await?;
            drop(turn);
            app.look_again();
            Ok(reply_json(&json!({"crawl": id})))
        }
        ["crawls", id] if parts.method == Method::PATCH => {
            let mut fields = fields(body, headers).await?;
            let note: Option<String> = fields.take("note")?;
            let looked_at: Option<BTreeMap<String, bool>> = fields.take("looked_at")?;
            fields.end()?;
            let looked_at = looked_at.unwrap_or_default();
            let edit = Edit { note, looked_at };
            let id = id.to_string();
            let notes = app.with_kept(move |kept| kept.edit(&id, &edit)).await?;
            app.crawls_changed();
            Ok(reply_json(
                &json!({"note": notes.note, "looked_at": notes.looked_at}),
            ))
        }
        ["crawls", id] => {
            let way = match query.get("forever").as_deref() {
                None => Way::ToTheRecycleBin,
                Some("yes") => Way::Forever,
                Some(_) => return Err(Refusal::of("bad_value", "forever")),
            };
            let id = id.to_string();
            app.with_kept(move |kept| kept.delete(&id, way)).await?;
            app.look_again();
            Ok(reply_json(&json!({"deleted": true})))
        }
        ["crawls", id, "data"] => files::data(app, id.to_string(), query.lang()?).await,
        ["crawls", id, _] => {
            let lang = query.lang()?;
            let since = files::since(&app.listing().await?, id, query.get("since"))?;
            files::changes(app, id.to_string(), since, lang).await
        }

        ["enter"] => {
            let mut fields = fields(body, headers).await?;
            let ticket: String = fields.take("ticket")?.unwrap_or_default();
            fields.end()?;
            let key = app.door().enter(&ticket, guard::key(headers));
            let key = key.map_err(|refused| match refused {
                Refused::Unknown => Refusal::new("ticket_unknown"),
                Refused::TooOld => Refusal::new("ticket_too_old"),
                Refused::AlreadyUsed => Refusal::new("ticket_used"),
            })?;
            Ok(reply_json(&json!({"key": key.told()})))
        }
        ["ticket"] => Ok(reply_json(
            &json!({"ticket": app.door().new_ticket().told()}),
        )),
        ["check"] => {
            let mut fields = fields(body, headers).await?;
            let cfg = options::config(&mut fields, &app.kept)?;
            fields.end()?;
            let mut told = options::told(&cfg);
            let of_site = app.kept.site_folder(cfg.seed.as_str());
            told["config_path"] = json!(of_site.join(CONFIG_FILE).to_string_lossy());
            Ok(reply_json(&told))
        }
        ["job"] => {
            let mut fields = fields(body, headers).await?;
            let cfg = options::config(&mut fields, &app.kept)?;
            fields.end()?;
            let job = app.begin(cfg)?;
            Ok(reply_json(&json!({"job": job.id})))
        }
        ["job", _] => {
            let mut fields = fields(body, headers).await?;
            let id: Option<String> = fields.take("job")?;
            let keep: Option<bool> = fields.take("keep")?;
            fields.end()?;
            let keep = keep.ok_or(Refusal::of("bad_value", "keep"))?;
            let how = if keep { Stop::Keep } else { Stop::ThrowAway };
            let job = app.job().filter(|job| id.as_ref() == Some(&job.id));
            if job.is_some_and(|job| job.stop(how)) {
                Ok(reply_json(&json!({"stopping": true})))
            } else {
                Err(Refusal::new("not_crawling"))
            }
        }
        ["files"] => {
            let mut fields = fields(body, headers).await?;
            let url = make_link(&app, &mut fields).await?;
            fields.end()?;
            Ok(reply_json(&url))
        }
        // There is only one, and the page cannot say another.
        ["open-folder"] => {
            fields(body, headers).await?.end()?;
            let open = app.open_folder;
            let opening = app.with_kept(move |kept| Ok(open(kept.root())));
            opening.await?.map_err(|why| {
                let why = format!("{:#}", why.root_cause());
                Refusal::new("no_folder").with("detail", why)
            })?;
            Ok(reply_json(&json!({"opened": true})))
        }
        // Only `quit` is left.
        _ => {
            let mut fields = fields(body, headers).await?;
            let crawl: Option<String> = fields.take("crawl")?;
            fields.end()?;
            let how = match crawl.as_deref() {
                None => None,
                Some("keep") => Some(Stop::Keep),
                Some("throw_away") => Some(Stop::ThrowAway),
                Some(_) => return Err(Refusal::of("bad_value", "crawl")),
            };
            app.close(how)?;
            Ok(reply_json(&json!({"closing": true})))
        }
    }
}

fn about(app: &App) -> Value {
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "folder": app.kept.root().to_string_lossy(),
        "checks": crate::checks::RULES.len(),
        "defaults": options::defaults(),
        "limits": {
            "at_once": AT_ONCE_MAX,
            "note": NOTE_MAX,
            "crawl_bytes": CRAWL_MAX,
        },
    })
}

fn crawls(app: &App, listing: &Listing) -> Value {
    let unreadable = listing.unreadable.iter();
    let unreadable =
        unreadable.map(|it| json!({"folder": it.folder, "bytes": it.bytes, "why": it.why}));
    json!({
        "bytes": listing.bytes(),
        "crawls": listing.crawls.iter().map(|it| crawl(app, it)).collect::<Vec<_>>(),
        "unreadable": unreadable.collect::<Vec<_>>(),
        "pending": listing.pending.len(),
    })
}

fn crawl(app: &App, crawl: &Crawl) -> Value {
    let brief = &crawl.brief;
    let folder = crawl.path.strip_prefix(app.kept.root());
    let folder = folder.unwrap_or(&crawl.path).to_string_lossy();
    json!({
        "id": crawl.id,
        "site": crawl.site,
        "folder": folder.replace('\\', "/"),
        "address": brief.seed,
        "started": brief.started,
        "duration_ms": brief.duration_ms,
        "version": brief.version,
        "truncated": brief.truncated,
        "interrupted": brief.interrupted,
        "bytes": crawl.bytes,
        "summary": brief.summary,
        "problems": brief.problems,
        "note": crawl.notes.note,
        "looked_at": crawl.notes.looked_at,
        "previous": crawl.previous,
        "change": crawl.change(),
        "again": options::again(brief, &app.kept),
    })
}

/// An address for one of the files of a crawl.
async fn make_link(app: &App, fields: &mut Fields) -> Result<Value, Refusal> {
    let id: String = fields.take("crawl")?.unwrap_or_default();
    let what: String = fields.take("file")?.unwrap_or_default();
    let what = What::named(&what).ok_or(Refusal::of("bad_value", "file"))?;
    let lang = lang(fields.take("lang")?)?;
    let since: Option<String> = fields.take("since")?;
    let listing = app.listing().await?;
    let crawl = listing.get(&id).ok_or(Refusal::new("no_crawl"))?;
    if what == What::Of(crate::report::File::Extracted) && crawl.brief.settings.extract.is_empty() {
        return Err(Refusal::of("nothing_extracted", "file"));
    }
    if what == What::Sitemap && !may_have_sitemap(&crawl.brief) {
        return Err(Refusal::of("no_sitemap", "file"));
    }
    let since = match what.needs_two() {
        true => Some(files::since(&listing, &id, since)?),
        false => None,
    };
    let file = what.file_name();
    let folder = crawl.path.strip_prefix(app.kept.root());
    let folder = folder.unwrap_or(&crawl.path).to_string_lossy();
    let name = format!("{} {file}", folder.replace(['/', '\\'], " "));
    let link = Link {
        crawl: id,
        since,
        what,
        lang,
        name: plain(&name),
    };
    let name = link.name.clone();
    let secret = app.links().add(link);
    let url = format!("/files/{}/{file}", secret.told());
    Ok(json!({"url": url, "save": format!("{url}?save=yes"), "name": name}))
}

/// What the summary knows. The rest is known when it is made.
fn may_have_sitemap(brief: &Brief) -> bool {
    let settings = &brief.settings;
    let is_site = settings.mode == Mode::Site && settings.max_depth.is_none();
    let pages = brief.summary.indexable_pages;
    is_site && brief.is_whole() && (1..=SITEMAP_MAX).contains(&pages)
}

/// Something that can go between quotes in a header, whoever wrote it.
fn plain(name: &str) -> String {
    let is_plain = |c: char| c.is_ascii_alphanumeric() || " .-_".contains(c);
    name.chars()
        .map(|c| if is_plain(c) { c } else { '_' })
        .collect()
}

async fn file(app: Arc<App>, rest: &[&str], query: Option<&str>) -> Result<Reply, Refusal> {
    let &[secret, name] = rest else {
        return Err(Refusal::new("not_found"));
    };
    let link = app.links().get(secret).cloned();
    let link = link.filter(|link| link.what.file_name() == name);
    let link = link.ok_or(Refusal::new("not_found"))?;
    let save = Query::new(query).get("save").is_some();
    files::file(app, link, save).await
}

fn lang(code: Option<String>) -> Result<Lang, Refusal> {
    let Some(code) = code else {
        return Ok(Lang::default());
    };
    Lang::from_code(&code).ok_or(Refusal::of("bad_value", "lang"))
}

/// What comes after the `?`.
struct Query(Vec<(String, String)>);

impl Query {
    fn new(text: Option<&str>) -> Self {
        let pairs = url::form_urlencoded::parse(text.unwrap_or_default().as_bytes());
        Self(pairs.into_owned().collect())
    }

    fn get(&self, name: &str) -> Option<String> {
        let found = self.0.iter().find(|(known, _)| known == name);
        found.map(|(_, value)| value.clone())
    }

    fn lang(&self) -> Result<Lang, Refusal> {
        lang(self.get("lang"))
    }
}

async fn fields(body: Incoming, headers: &HeaderMap) -> Result<Fields, Refusal> {
    guard::check_type(headers, "application/json")?;
    Fields::new(&read(body, headers, JSON_MAX).await?)
}

async fn read(mut body: Incoming, headers: &HeaderMap, most: usize) -> Result<Vec<u8>, Refusal> {
    let told = headers.get(CONTENT_LENGTH).and_then(|n| n.to_str().ok());
    let told = told.and_then(|n| n.parse::<u64>().ok()).unwrap_or(0);
    if told > most as u64 {
        return Err(Refusal::new("too_large"));
    }
    let mut bytes = Vec::with_capacity(told as usize);
    loop {
        let piece = tokio::time::timeout(SILENCE, body.frame()).await;
        let bad = Refusal::new("bad_request");
        let Some(piece) = piece.map_err(|_| Refusal::new("bad_request"))? else {
            return Ok(bytes);
        };
        if let Ok(piece) = piece.map_err(|_| bad)?.into_data() {
            if bytes.len() + piece.len() > most {
                return Err(Refusal::new("too_large"));
            }
            bytes.extend_from_slice(&piece);
        }
    }
}
