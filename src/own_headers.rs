//! The headers that people add to the requests with `--header`: a cookie, a
//! token, a language.
//!
//! They can be secrets. They are sent only to the origin of the start URL
//! ([`crate::config::Config::request`]), and only their names are ever written
//! or said, not even in the errors: whoever reads one may be looking over a
//! shoulder, or at the log of a CI.

use std::path::Path;

use anyhow::{Context, Result, bail};
use reqwest::header::{AUTHORIZATION, COOKIE, HeaderMap, HeaderName, HeaderValue};

use crate::{BRAND, text_file};

/// The usual name of a file of headers, for the command that repeats a crawl.
pub const HEADERS_FILE: &str = "headers.txt";

/// The ones that say how the request itself is done.
const RESERVED: &[&str] = &[
    "accept",
    "accept-encoding",
    "connection",
    "content-length",
    "expect",
    "host",
    "keep-alive",
    "proxy-authorization",
    "proxy-connection",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
];

#[derive(Debug, Clone, Default)]
pub struct OwnHeaders {
    /// As they were written.
    names: Vec<String>,
    /// The values are marked as sensitive, so that they are not printed.
    headers: HeaderMap,
}

impl OwnHeaders {
    /// `args` are `Name: value`, or `@file` for a file with one per line.
    pub fn read(args: &[String]) -> Result<Self> {
        let mut own = Self::default();
        for arg in args {
            if let Some(file) = arg.strip_prefix('@') {
                let text = text_file::read(Path::new(file))?;
                for (number, line) in text_file::lines(&text) {
                    own.add(line)
                        .with_context(|| format!("{file}, line {number}"))?;
                }
            } else {
                own.add(arg).context("in --header")?;
            }
        }
        Ok(own)
    }

    /// The headers in `text`, one per line. Here nothing is the name of a file.
    /// If one is wrong, its line and why.
    pub fn from_text(text: &str) -> Result<Self, (usize, anyhow::Error)> {
        let mut own = Self::default();
        for (number, line) in text_file::lines(text) {
            own.add(line).map_err(|error| (number, error))?;
        }
        Ok(own)
    }

    fn add(&mut self, line: &str) -> Result<()> {
        let Some((name, value)) = line.split_once(':') else {
            bail!("a header is written as 'Name: value'");
        };
        let (name, value) = (name.trim(), value.trim());
        let Ok(header) = HeaderName::from_bytes(name.as_bytes()) else {
            bail!("a header is written as 'Name: value', and what is before the ':' is not a name");
        };
        if header == "user-agent" {
            bail!("for the User-Agent there is --user-agent");
        }
        if RESERVED.contains(&header.as_str()) {
            bail!("{BRAND} sets the header '{name}' itself");
        }
        if value.is_empty() {
            bail!(
                "the header '{name}' has no value. If it comes from an environment variable, \
                 it may not be set"
            );
        }
        // Several cookies travel in one header.
        let before = self.headers.get(&header).filter(|_| header == COOKIE);
        let joined = before.map(|before| [before.as_bytes(), b"; ", value.as_bytes()].concat());
        let value = joined.as_deref().unwrap_or(value.as_bytes());
        let valid = HeaderValue::from_bytes(value).ok();
        let Some(mut value) = valid.filter(|value| value.as_bytes().is_ascii()) else {
            bail!("the value of the header '{name}' has characters that a header cannot have");
        };
        value.set_sensitive(true);
        if self.headers.insert(&header, value).is_none() {
            self.names.push(name.into());
        } else if header != COOKIE {
            bail!("the header '{name}' is there twice");
        }
        Ok(())
    }

    pub fn names(&self) -> &[String] {
        &self.names
    }

    pub fn has_authorization(&self) -> bool {
        self.headers.contains_key(AUTHORIZATION)
    }

    pub(crate) fn to_send(&self) -> &HeaderMap {
        &self.headers
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_never_the_name_of_a_file() {
        let own = OwnHeaders::from_text("Cookie: a=1\n\nX-Key: @secret.txt\n").unwrap();
        assert_eq!(own.names(), ["Cookie", "X-Key"]);
        assert_eq!(own.to_send()["x-key"], "@secret.txt");
        for text in ["A: 1\n@Cargo.toml", "A: 1\n@Cargo.toml: x"] {
            assert_eq!(OwnHeaders::from_text(text).unwrap_err().0, 2);
        }
    }

    fn read(args: &[&str]) -> Result<OwnHeaders> {
        OwnHeaders::read(&args.iter().map(ToString::to_string).collect::<Vec<_>>())
    }

    #[test]
    fn names_values_and_cookies() {
        let own = read(&["X-Preview: a:b", "Cookie: a=1", "cookie: b=2; c=3"]).unwrap();
        assert_eq!(own.names(), ["X-Preview", "Cookie"]);
        assert_eq!(own.to_send()["x-preview"], "a:b");
        assert_eq!(own.to_send()["cookie"], "a=1; b=2; c=3");
        assert!(!own.has_authorization());
    }

    /// No message has a value, and neither has what a panic would print.
    #[test]
    fn mistakes_do_not_say_the_secret() {
        for (arg, said) in [
            ("s3cret", "'Name: value'"),
            ("s3cret and: more", "is not a name"),
            ("Authorization:", "'Authorization' has no value"),
            ("X-Key: s3cret\u{1}", "the header 'X-Key' has characters"),
            ("X-Key: s3cretñ", "the header 'X-Key' has characters"),
            ("User-Agent: s3cret", "--user-agent"),
            ("Host: s3cret", "sets the header 'Host' itself"),
        ] {
            let error = format!("{:#}", read(&[arg]).unwrap_err());
            assert!(error.contains(said), "'{said}' not in: {error}");
            assert!(!error.contains("s3cret"), "{error}");
        }
        let twice = format!(
            "{:#}",
            read(&["X-Key: s3cret", "x-key: s3cret"]).unwrap_err()
        );
        assert!(twice.contains("twice") && !twice.contains("s3cret"));
        let own = read(&["X-Key: s3cret", "Cookie: s3cret=1"]).unwrap();
        assert!(!format!("{own:?}").contains("s3cret"));
    }
}
