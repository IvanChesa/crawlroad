//! What was found on a URL, beyond the rule: numbers, other URLs, the text
//! of a title.
//!
//! [`Detail`] is the finding as data. [`Detail::parts`] says it as a phrase
//! in one language, keeping apart what we say, the URLs it names and the
//! words taken from the page, so that a report can link the first and mark
//! the second.
//!
//! Here are the findings that several families of rules share. The ones that
//! only one family has are in its file, in `src/checks/`. To add a language,
//! write its phrases next to the English ones: from the data, not from the
//! English phrase.
//!
//! [`failure`] says why a request failed, which the crawler records in English.

use std::borrow::Cow;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::checks::{
    addresses, content, hreflang, indexing, links, metadata, redirects, resources, responses,
    sitemaps, structured_data,
};
use crate::explanations::Lang;
use crate::model::Page;
use crate::saved::present;

/// What the server answered, or why there is no answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Answer {
    #[serde(deserialize_with = "present")]
    pub status: Option<u16>,
    #[serde(deserialize_with = "present")]
    pub error: Option<String>,
    pub blocked_by_robots: bool,
}

impl Answer {
    pub fn of(page: &Page) -> Self {
        Self {
            status: page.status,
            // A page can answer and fail later, while its body is read.
            error: page.error.clone().filter(|_| page.status.is_none()),
            blocked_by_robots: page.blocked_by_robots,
        }
    }

    pub(crate) fn say(&self, lang: Lang) -> String {
        match (lang, self.status, &self.error) {
            (Lang::En, Some(status), _) => status.to_string(),
            (Lang::En, None, Some(error)) => error.clone(),
            (Lang::En, None, None) if self.blocked_by_robots => "blocked by robots.txt".into(),
            (Lang::En, None, None) => "not fetched".into(),
            (Lang::Es, Some(status), _) => format!("responde {status}"),
            (Lang::Es, None, Some(error)) => format!("no responde: {}", failure(error, lang)),
            (Lang::Es, None, None) if self.blocked_by_robots => "bloqueada por robots.txt".into(),
            (Lang::Es, None, None) => "no se ha pedido".into(),
        }
    }
}

/// The pages that link to a URL.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinkedFrom {
    pub pages: usize,
    /// One of them.
    pub example: String,
}

impl LinkedFrom {
    /// What goes before the example.
    pub(crate) fn say(&self, lang: Lang) -> String {
        match (lang, self.pages) {
            (Lang::En, n) => format!("linked from {}, e.g. ", plural(n, "page")),
            // With a single page there is no example to give: it is that one.
            (Lang::Es, 1) => "enlazada desde 1 página: ".into(),
            (Lang::Es, n) => format!("enlazada desde {} páginas, por ejemplo ", lang.number(n)),
        }
    }
}

/// A tag that a page should have once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tag {
    Title,
    Description,
    Canonical,
    H1,
}

/// In JSON, an object with the fields of its kind, or `null`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Detail {
    /// The rule says it all.
    #[default]
    None,
    /// A URL that does not answer 200.
    Answer {
        #[serde(flatten)]
        answer: Answer,
        #[serde(deserialize_with = "present")]
        redirect_to: Option<String>,
        #[serde(deserialize_with = "present")]
        linked_from: Option<LinkedFrom>,
    },
    Linked {
        linked_from: LinkedFrom,
    },
    /// A tag that is there several times.
    Repeated {
        tag: Tag,
        count: usize,
    },
    /// Something that other pages have too.
    Shared {
        other_pages: usize,
        /// One of them.
        example: String,
    },

    // The findings of a single family. [`Detail::read`] reads them.
    #[serde(skip_deserializing)]
    Addresses(addresses::Finding),
    #[serde(skip_deserializing)]
    Content(content::Finding),
    #[serde(skip_deserializing)]
    Hreflang(hreflang::Finding),
    #[serde(skip_deserializing)]
    Indexing(indexing::Finding),
    #[serde(skip_deserializing)]
    Links(links::Finding),
    #[serde(skip_deserializing)]
    Metadata(metadata::Finding),
    #[serde(skip_deserializing)]
    Redirects(redirects::Finding),
    #[serde(skip_deserializing)]
    Resources(resources::Finding),
    #[serde(skip_deserializing)]
    Responses(responses::Finding),
    #[serde(skip_deserializing)]
    Sitemaps(sitemaps::Finding),
    #[serde(skip_deserializing)]
    StructuredData(structured_data::Finding),

    /// Read from a file, and with a shape that this version does not know.
    #[serde(skip_deserializing)]
    Unknown(Value),
}

/// A piece of a phrase.
#[derive(Debug, Clone, PartialEq)]
pub enum Part<'a> {
    /// Our own words.
    Text(String),
    /// A URL.
    Url(&'a str),
    /// Words taken from the page, in the language of the page.
    Quote(&'a str),
}

impl Detail {
    /// Read what [`Detail`] writes. The shape says what it is, so it is only
    /// taken for something if writing that gives the same again.
    pub(crate) fn read(data: Value) -> Self {
        fn shape<'a, T: Deserialize<'a>>(data: &'a Value, of: fn(T) -> Detail) -> Option<Detail> {
            let detail = of(T::deserialize(data).ok()?);
            (serde_json::to_value(&detail).ok()? == *data).then_some(detail)
        }
        let read = shape(&data, |shared: Detail| shared)
            .or_else(|| shape(&data, Detail::Addresses))
            .or_else(|| shape(&data, Detail::Content))
            .or_else(|| shape(&data, Detail::Hreflang))
            .or_else(|| shape(&data, Detail::Indexing))
            .or_else(|| shape(&data, Detail::Links))
            .or_else(|| shape(&data, Detail::Metadata))
            .or_else(|| shape(&data, Detail::Redirects))
            .or_else(|| shape(&data, Detail::Resources))
            .or_else(|| shape(&data, Detail::Responses))
            .or_else(|| shape(&data, Detail::Sitemaps))
            .or_else(|| shape(&data, Detail::StructuredData));
        read.unwrap_or(Detail::Unknown(data))
    }

    pub fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        match self {
            Detail::Addresses(finding) => finding.parts(lang),
            Detail::Content(finding) => finding.parts(lang),
            Detail::Hreflang(finding) => finding.parts(lang),
            Detail::Indexing(finding) => finding.parts(lang),
            Detail::Links(finding) => finding.parts(lang),
            Detail::Metadata(finding) => finding.parts(lang),
            Detail::Redirects(finding) => finding.parts(lang),
            Detail::Resources(finding) => finding.parts(lang),
            Detail::Responses(finding) => finding.parts(lang),
            Detail::Sitemaps(finding) => finding.parts(lang),
            Detail::StructuredData(finding) => finding.parts(lang),
            shared => match lang {
                Lang::En => english(shared),
                Lang::Es => spanish(shared),
            },
        }
    }

    /// The whole phrase as plain text.
    pub fn phrase(&self, lang: Lang) -> String {
        self.parts(lang)
            .iter()
            .map(|part| match part {
                Part::Text(text) => text.as_str(),
                Part::Url(text) | Part::Quote(text) => text,
            })
            .collect()
    }
}

/// The phrase in English: the `detail` of `issues.csv` and `crawl.json`.
impl fmt::Display for Detail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.phrase(Lang::En))
    }
}

/// `urls`, with `separator` between them.
pub(crate) fn joined<'a>(urls: &'a [String], separator: &str) -> Vec<Part<'a>> {
    let mut parts = Vec::new();
    for (i, url) in urls.iter().enumerate() {
        if i > 0 {
            parts.push(Part::Text(separator.into()));
        }
        parts.push(Part::Url(url));
    }
    parts
}

/// The other URLs of a finding about `affected` of them, which is told on one:
/// "; also A, B and 3 more". `others` are the ones that are named.
pub(crate) fn also(affected: usize, others: &[String], lang: Lang) -> Vec<Part<'_>> {
    let (also, and) = match lang {
        Lang::En => ("also", "and"),
        Lang::Es => ("también", "y"),
    };
    let mut parts = Vec::new();
    let rest = affected.saturating_sub(1 + others.len());
    for (i, url) in others.iter().enumerate() {
        let last = i + 1 == others.len() && rest == 0;
        parts.push(Part::Text(match i {
            0 => format!("; {also} "),
            _ if last => format!(" {and} "),
            _ => ", ".into(),
        }));
        parts.push(Part::Url(url));
    }
    if rest > 0 {
        parts.push(Part::Text(match lang {
            Lang::En => format!(" and {rest} more"),
            Lang::Es => format!(" y {} más", lang.number(rest)),
        }));
    }
    parts
}

/// `n` and the English word that goes with it.
pub(crate) fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}

/// `n` and the Spanish word that goes with it.
pub(crate) fn cantidad(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", Lang::Es.number(n), if n == 1 { one } else { many })
}

fn english(detail: &Detail) -> Vec<Part<'_>> {
    let text = |text: String| vec![Part::Text(text)];
    match detail {
        Detail::None => Vec::new(),
        Detail::Answer {
            answer,
            redirect_to,
            linked_from,
        } => {
            let mut said = answer.say(Lang::En);
            let mut parts = Vec::new();
            if let Some(target) = redirect_to {
                parts.push(Part::Text(format!("{said} to ")));
                parts.push(Part::Url(target));
                said = String::new();
            }
            if let Some(from) = linked_from {
                said.push_str("; ");
                said.push_str(&from.say(Lang::En));
                parts.push(Part::Text(said));
                parts.push(Part::Url(&from.example));
            } else if !said.is_empty() {
                parts.push(Part::Text(said));
            }
            parts
        }
        Detail::Linked { linked_from } => vec![
            Part::Text(linked_from.say(Lang::En)),
            Part::Url(&linked_from.example),
        ],
        Detail::Repeated { tag, count } => text(match tag {
            Tag::Title => format!("{count} <title> tags"),
            Tag::Description => format!("{count} meta descriptions"),
            Tag::Canonical => format!("{count} canonical tags"),
            Tag::H1 => format!("{count} <h1> tags"),
        }),
        Detail::Shared {
            other_pages,
            example,
        } => vec![
            Part::Text(format!(
                "shared with {}, e.g. ",
                plural(*other_pages, "other page")
            )),
            Part::Url(example),
        ],
        // Said by their own family.
        _ => Vec::new(),
    }
}

fn spanish(detail: &Detail) -> Vec<Part<'_>> {
    let text = |text: String| vec![Part::Text(text)];
    match detail {
        Detail::None => Vec::new(),
        Detail::Answer {
            answer,
            redirect_to,
            linked_from,
        } => {
            let mut parts = match (redirect_to, answer.status) {
                (Some(target), Some(status)) => vec![
                    Part::Text(format!("redirige ({status}) a ")),
                    Part::Url(target),
                ],
                _ => text(answer.say(Lang::Es)),
            };
            if let Some(from) = linked_from {
                let linked = format!("; {}", from.say(Lang::Es));
                match parts.last_mut() {
                    Some(Part::Text(said)) => said.push_str(&linked),
                    _ => parts.push(Part::Text(linked)),
                }
                parts.push(Part::Url(&from.example));
            }
            parts
        }
        Detail::Linked { linked_from } => vec![
            Part::Text(linked_from.say(Lang::Es)),
            Part::Url(&linked_from.example),
        ],
        Detail::Repeated { tag, count } => text(match tag {
            Tag::Title => cantidad(*count, "etiqueta <title>", "etiquetas <title>"),
            Tag::Description => cantidad(*count, "meta description", "meta descriptions"),
            Tag::Canonical => cantidad(*count, "etiqueta canonical", "etiquetas canonical"),
            Tag::H1 => cantidad(*count, "etiqueta <h1>", "etiquetas <h1>"),
        }),
        Detail::Shared {
            other_pages,
            example,
        } => vec![
            Part::Text(match other_pages {
                1 => "también en otra página: ".into(),
                n => format!(
                    "también en otras {} páginas, por ejemplo ",
                    Lang::Es.number(*n)
                ),
            }),
            Part::Url(example),
        ],
        // Said by their own family.
        _ => Vec::new(),
    }
}

/// Why a request failed, as [`crate::crawler::describe_error`] recorded it,
/// in `lang`.
///
/// What it recorded is a kind, in English, and the cause that the system or a
/// library gave, in whatever language they speak. The usual causes are told
/// here in our own words; any other is quoted as it came, because it may be
/// the only clue there is.
pub fn failure(error: &str, lang: Lang) -> Cow<'_, str> {
    match lang {
        Lang::En => Cow::Borrowed(error),
        Lang::Es => Cow::Owned(failure_in_spanish(error)),
    }
}

/// Why a request could not be answered, when it is one of the usual causes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    Refused,
    Reset,
    TimedOut,
    NoSuchDomain,
    Closed,
    CertificateExpired,
    CertificateNotTrusted,
    CertificateOfAnother,
    CertificateNotValid,
}

impl Cause {
    /// The cause of an error that the crawler recorded.
    pub fn of(error: &str) -> Option<Self> {
        match error.split_once(": ") {
            _ if error == "timed out" => Some(Cause::TimedOut),
            Some((_, cause)) => cause_of(cause),
            None => None,
        }
    }

    fn in_spanish(self) -> &'static str {
        match self {
            Cause::Refused => "el servidor rechazó la conexión",
            Cause::Reset => "el servidor cortó la conexión",
            Cause::TimedOut => "el servidor no contestó",
            Cause::NoSuchDomain => "no se encontró el dominio",
            Cause::Closed => "el servidor cerró la conexión",
            Cause::CertificateExpired => "el certificado ha caducado",
            Cause::CertificateNotTrusted => "el certificado no es de confianza",
            Cause::CertificateOfAnother => "el certificado es de otro dominio",
            Cause::CertificateNotValid => "el certificado no es válido",
        }
    }
}

fn cause_of(cause: &str) -> Option<Cause> {
    // The number of the error does not depend on the language of the system.
    let code: Option<i64> = cause
        .rsplit_once("(os error ")
        .and_then(|(_, rest)| rest.split(')').next()?.parse().ok());
    let lower = cause.to_ascii_lowercase();
    let says = |words: &[&str]| words.iter().any(|word| lower.contains(word));
    match code {
        // Linux, macOS, Windows.
        Some(111 | 61 | 10061) => Some(Cause::Refused),
        Some(104 | 54 | 10054) => Some(Cause::Reset),
        Some(110 | 60 | 10060) => Some(Cause::TimedOut),
        Some(11001 | 11002 | 11004) => Some(Cause::NoSuchDomain),
        // Schannel, the TLS of Windows: SEC_E_CERT_EXPIRED,
        // SEC_E_UNTRUSTED_ROOT and SEC_E_WRONG_PRINCIPAL, and the CERT_E_*
        // that mean the same.
        Some(-2146893016 | -2146762495) => Some(Cause::CertificateExpired),
        Some(-2146893019 | -2146762487) => Some(Cause::CertificateNotTrusted),
        Some(-2146893022 | -2146762481) => Some(Cause::CertificateOfAnother),
        _ if says(&[
            "failed to lookup address",
            "name or service not known",
            "nodename nor servname",
            "no address associated",
        ]) =>
        {
            Some(Cause::NoSuchDomain)
        }
        _ if says(&["connection closed before message completed"]) => Some(Cause::Closed),
        // rustls, the TLS of Linux and macOS.
        _ if says(&["invalid peer certificate"]) => Some(if says(&["expired"]) {
            Cause::CertificateExpired
        } else if says(&["notvalidforname", "not valid for name"]) {
            Cause::CertificateOfAnother
        } else if says(&["unknownissuer"]) {
            Cause::CertificateNotTrusted
        } else {
            Cause::CertificateNotValid
        }),
        _ => None,
    }
}

fn failure_in_spanish(error: &str) -> String {
    let (kind, cause) = error.split_once(": ").unwrap_or((error, ""));
    let said = match kind {
        "timed out" => "se agotó el tiempo de espera",
        "connection failed" => "falló la conexión",
        "redirect failed" => "falló la redirección",
        "bad response body" => "la respuesta llegó incompleta o dañada",
        "request failed" => "falló la petición",
        // Not one of ours: a message we know nothing about.
        _ => return format!("falló la petición («{error}»)"),
    };
    if cause.is_empty() {
        return said.into();
    }
    // These are in our own words: see `headers::decompress`.
    if let Some(name) = cause.strip_prefix("unknown compression ") {
        let name = name.trim_matches('\'');
        return format!("está comprimida con «{name}», que no se ha pedido");
    }
    if let Some((name, _)) = cause
        .strip_prefix("bad ")
        .and_then(|rest| rest.split_once(" compression: "))
    {
        return format!("dice estar comprimida con {name}, pero no se puede descomprimir");
    }
    let known = cause_of(cause).map(Cause::in_spanish);
    match known {
        // The cause says it all, and better.
        Some(known) => known.into(),
        None => format!("{said} («{cause}»)"),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::testing::assert_said;

    fn answer(status: Option<u16>, error: Option<&str>) -> Answer {
        Answer {
            status,
            error: error.map(String::from),
            blocked_by_robots: false,
        }
    }

    fn from(pages: usize) -> LinkedFrom {
        LinkedFrom {
            pages,
            example: "https://a.com/".into(),
        }
    }

    /// The Spanish is written from the data: with a single page there is no
    /// "for example", and singulars and plurals agree.
    #[test]
    fn every_shared_detail() {
        let answered = |answer, redirect_to: Option<&str>, linked_from| Detail::Answer {
            answer,
            redirect_to: redirect_to.map(String::from),
            linked_from,
        };
        let blocked = Answer {
            blocked_by_robots: true,
            ..answer(None, None)
        };
        let repeated = |tag, count| Detail::Repeated { tag, count };
        let shared = |other_pages| Detail::Shared {
            other_pages,
            example: "https://a.com/b".into(),
        };
        let json = |status: Option<u16>, error: Option<&str>, to: Option<&str>, pages: usize| {
            json!({
                "status": status, "error": error, "blocked_by_robots": false,
                "redirect_to": to,
                "linked_from": (pages > 0)
                    .then(|| json!({"pages": pages, "example": "https://a.com/"})),
            })
        };
        let new = Some("https://a.com/new");
        assert_said(&[
            (Detail::None, "", "", json!(null)),
            (
                answered(answer(Some(404), None), None, None),
                "404",
                "responde 404",
                json(Some(404), None, None, 0),
            ),
            (
                answered(answer(Some(404), None), None, Some(from(1))),
                "404; linked from 1 page, e.g. https://a.com/",
                "responde 404; enlazada desde 1 página: https://a.com/",
                json(Some(404), None, None, 1),
            ),
            (
                answered(answer(Some(404), None), None, Some(from(12_000))),
                "404; linked from 12000 pages, e.g. https://a.com/",
                "responde 404; enlazada desde 12.000 páginas, por ejemplo https://a.com/",
                json(Some(404), None, None, 12_000),
            ),
            (
                answered(answer(None, Some("timed out")), None, Some(from(2))),
                "timed out; linked from 2 pages, e.g. https://a.com/",
                "no responde: se agotó el tiempo de espera; enlazada desde 2 páginas, \
                 por ejemplo https://a.com/",
                json(None, Some("timed out"), None, 2),
            ),
            (
                answered(answer(Some(301), None), new, Some(from(1))),
                "301 to https://a.com/new; linked from 1 page, e.g. https://a.com/",
                "redirige (301) a https://a.com/new; enlazada desde 1 página: https://a.com/",
                json(Some(301), None, new, 1),
            ),
            (
                answered(answer(Some(302), None), new, None),
                "302 to https://a.com/new",
                "redirige (302) a https://a.com/new",
                json(Some(302), None, new, 0),
            ),
            (
                answered(answer(None, None), None, None),
                "not fetched",
                "no se ha pedido",
                json(None, None, None, 0),
            ),
            (
                answered(blocked, None, None),
                "blocked by robots.txt",
                "bloqueada por robots.txt",
                json!({
                    "status": null, "error": null, "blocked_by_robots": true,
                    "redirect_to": null, "linked_from": null
                }),
            ),
            (
                Detail::Linked {
                    linked_from: from(3),
                },
                "linked from 3 pages, e.g. https://a.com/",
                "enlazada desde 3 páginas, por ejemplo https://a.com/",
                json!({"linked_from": {"pages": 3, "example": "https://a.com/"}}),
            ),
            (
                repeated(Tag::Title, 2),
                "2 <title> tags",
                "2 etiquetas <title>",
                json!({"tag": "title", "count": 2}),
            ),
            (
                repeated(Tag::Description, 2),
                "2 meta descriptions",
                "2 meta descriptions",
                json!({"tag": "description", "count": 2}),
            ),
            (
                repeated(Tag::Canonical, 3),
                "3 canonical tags",
                "3 etiquetas canonical",
                json!({"tag": "canonical", "count": 3}),
            ),
            (
                repeated(Tag::H1, 2),
                "2 <h1> tags",
                "2 etiquetas <h1>",
                json!({"tag": "h1", "count": 2}),
            ),
            (
                shared(1),
                "shared with 1 other page, e.g. https://a.com/b",
                "también en otra página: https://a.com/b",
                json!({"other_pages": 1, "example": "https://a.com/b"}),
            ),
            (
                shared(4),
                "shared with 4 other pages, e.g. https://a.com/b",
                "también en otras 4 páginas, por ejemplo https://a.com/b",
                json!({"other_pages": 4, "example": "https://a.com/b"}),
            ),
        ]);
    }

    #[test]
    fn failures_in_spanish() {
        for (error, said) in [
            ("timed out", "se agotó el tiempo de espera"),
            (
                "connection failed: Connection refused (os error 111)",
                "el servidor rechazó la conexión",
            ),
            // The same thing on a Windows in another language.
            (
                "connection failed: Es konnte keine Verbindung hergestellt werden (os error 10061)",
                "el servidor rechazó la conexión",
            ),
            (
                "connection failed: failed to lookup address information: Name or service not known",
                "no se encontró el dominio",
            ),
            (
                "connection failed: invalid peer certificate: certificate expired: verification time…",
                "el certificado ha caducado",
            ),
            (
                "connection failed: invalid peer certificate: UnknownIssuer",
                "el certificado no es de confianza",
            ),
            (
                "request failed: connection closed before message completed",
                "el servidor cerró la conexión",
            ),
            (
                "bad response body: unknown compression 'zstd'",
                "está comprimida con «zstd», que no se ha pedido",
            ),
            (
                "bad response body: bad gzip compression: invalid gzip header",
                "dice estar comprimida con gzip, pero no se puede descomprimir",
            ),
            // What is not known is not hidden.
            (
                "bad response body: corrupt deflate stream",
                "la respuesta llegó incompleta o dañada («corrupt deflate stream»)",
            ),
            ("something new", "falló la petición («something new»)"),
        ] {
            assert_eq!(failure(error, Lang::Es), said);
            assert_eq!(failure(error, Lang::En), error);
        }
    }
}
