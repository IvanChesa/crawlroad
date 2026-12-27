//! Which requests are listened to.
//!
//! Any page that is open in the same browser can send requests to this
//! computer, and any program of this computer too. The key stops them all. The
//! rest is so that one mistake is not enough.

use hyper::header::{AUTHORIZATION, CONTENT_TYPE, HOST, HeaderMap, HeaderName, ORIGIN};
use hyper::http::request::Parts;
use hyper::{Method, header};

use super::App;
use super::reply::{Refusal, Reply};

/// What can be asked for without a key: there is nothing private in it.
fn is_open(path: &str) -> bool {
    path == "/api/enter"
}

pub fn check(app: &App, request: &Parts) -> Result<(), Refusal> {
    let headers = &request.headers;
    // A name of somebody else that resolves to this computer (DNS rebinding)
    // is of the same origin for the browser, and here is where it is seen.
    // The browser never sends the whole address in the first line.
    if one(headers, &HOST) != Ok(Some(&app.host)) || request.uri.authority().is_some() {
        return Err(Refusal::new("wrong_address"));
    }
    match one(headers, &ORIGIN) {
        Ok(None) => {}
        Ok(Some(origin)) if origin == app.origin => {}
        _ => return Err(Refusal::new("foreign_page")),
    }

    let path = request.uri.path();
    let is_api = path.starts_with("/api/");
    // Following a link that brings here is not using it: what is served then
    // is an empty page, that has no key, or a file whose address is a secret.
    // A report that is reloaded comes like this, because it is of nobody's
    // origin.
    let is_visit = request.method == Method::GET
        && !is_api
        && one(headers, &SEC_FETCH_MODE) == Ok(Some("navigate"))
        && one(headers, &SEC_FETCH_DEST) == Ok(Some("document"));
    match one(headers, &SEC_FETCH_SITE) {
        // Without it, it is an old browser or another program.
        Ok(None | Some("same-origin" | "none")) => {}
        // `same-site` is another port of this computer.
        _ if is_visit => {}
        _ => return Err(Refusal::new("foreign_page")),
    }

    if !is_api || is_open(path) {
        return Ok(());
    }
    let key = match one(headers, &AUTHORIZATION) {
        Ok(Some(value)) => value.strip_prefix("Bearer ").unwrap_or_default(),
        _ => "",
    };
    // The key of the program that opens a second time only asks for tickets.
    let is_helper = path == "/api/ticket" && app.helper.is(key);
    if is_helper || app.door().opens(key) {
        Ok(())
    } else {
        Err(Refusal::new("no_key"))
    }
}

const SEC_FETCH_SITE: HeaderName = HeaderName::from_static("sec-fetch-site");
const SEC_FETCH_MODE: HeaderName = HeaderName::from_static("sec-fetch-mode");
const SEC_FETCH_DEST: HeaderName = HeaderName::from_static("sec-fetch-dest");

/// The value of a header that has to come once, if it comes.
fn one<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Result<Option<&'a str>, ()> {
    let mut all = headers.get_all(name).iter();
    match (all.next(), all.next()) {
        (None, _) => Ok(None),
        (Some(value), None) => value.to_str().map(Some).map_err(|_| ()),
        _ => Err(()),
    }
}

/// The type of what is sent, that a form of another page cannot choose.
pub fn check_type(headers: &HeaderMap, wanted: &str) -> Result<(), Refusal> {
    let given = one(headers, &CONTENT_TYPE).ok().flatten().unwrap_or("");
    let given = given.split(';').next().unwrap_or_default().trim();
    if given.eq_ignore_ascii_case(wanted) {
        Ok(())
    } else {
        Err(Refusal::new("wrong_type"))
    }
}

/// The key that a page says it has, when it is not required.
pub fn key(headers: &HeaderMap) -> Option<&str> {
    let value = one(headers, &AUTHORIZATION).ok().flatten()?;
    value.strip_prefix("Bearer ")
}

/// The pages of the application: only what is served from here, and nobody can
/// put them in a frame.
const OWN_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; \
    img-src 'self' data:; font-src 'self'; connect-src 'self'; base-uri 'none'; \
    form-action 'none'; frame-ancestors 'none'";

/// The files of a crawl. `sandbox` without `allow-same-origin` gives them an
/// origin of their own, that is nobody's: if something of the crawled site got
/// to run, it could not read the key nor ask this program for anything. The
/// links that they open are normal pages.
pub const FILE_POLICY: &str = "sandbox allow-scripts allow-popups \
    allow-popups-to-escape-sandbox allow-modals allow-downloads; default-src 'none'; \
    script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; font-src data:; \
    base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

/// What every answer carries, whatever it is.
pub fn seal(reply: &mut Reply) {
    let headers = reply.headers_mut();
    for (name, value) in [
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::X_FRAME_OPTIONS, "DENY"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::CACHE_CONTROL, "no-store"),
        (
            HeaderName::from_static("cross-origin-resource-policy"),
            "same-origin",
        ),
        (
            HeaderName::from_static("cross-origin-opener-policy"),
            "same-origin",
        ),
    ] {
        headers.insert(name, header::HeaderValue::from_static(value));
    }
    headers
        .entry(header::CONTENT_SECURITY_POLICY)
        .or_insert(header::HeaderValue::from_static(OWN_POLICY));
}
