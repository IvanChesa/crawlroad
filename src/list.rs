//! The list of URLs of `--list`: one per line.

use std::io::Read;
use std::path::Path;

use anyhow::{Context, Result, bail};
use url::Url;

use crate::text_file;
use crate::urls::{self, Scope};

/// Read the list in `path`, or in the standard input if it is `-`. `seed` says
/// which site it is for.
pub fn read(path: &Path, seed: &Url, include_subdomains: bool) -> Result<Vec<Url>> {
    let from_input = path == Path::new("-");
    let text = if from_input {
        let mut bytes = Vec::new();
        std::io::stdin()
            .read_to_end(&mut bytes)
            .context("could not read the list from the standard input")?;
        text_file::decode(&bytes)
    } else {
        text_file::read(path)?
    };
    parse(&text, seed, &Scope::new(seed, include_subdomains)).with_context(|| {
        if from_input {
            "in the list of the standard input".into()
        } else {
            path.display().to_string()
        }
    })
}

/// A line of a list that cannot be crawled.
#[derive(Debug)]
pub struct BadLine {
    pub number: usize,
    /// It is a URL, but of another site.
    pub is_elsewhere: bool,
    text: String,
}

impl std::fmt::Display for BadLine {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "line {}: {}", self.number, self.text)
    }
}

impl std::error::Error for BadLine {}

/// The URLs in the text of a list. The error is a [`BadLine`], or that there is
/// nothing in it.
pub fn from_text(text: &str, seed: &Url, include_subdomains: bool) -> Result<Vec<Url>> {
    parse(text, seed, &Scope::new(seed, include_subdomains))
}

/// The URLs in `text`, once each. Anything else in it is an error: an address
/// that is skipped without a word would look like one that was checked.
fn parse(text: &str, seed: &Url, scope: &Scope) -> Result<Vec<Url>> {
    let mut found: Vec<Url> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (number, line) in text_file::lines(text) {
        let url = if line.starts_with('/') && !line.starts_with("//") {
            seed.join(line).ok()
        } else {
            Url::parse(line).ok()
        };
        let Some(url) = url.filter(|url| matches!(url.scheme(), "http" | "https")) else {
            let text = format!(
                "'{line}' is not a URL such as {}about, nor a path such as /about",
                urls::normalize(seed.join("/").unwrap_or(seed.clone()))
            );
            bail!(BadLine {
                number,
                is_elsewhere: false,
                text,
            });
        };
        if !scope.contains(&url) {
            let text = format!(
                "{} is not on {}. A list is for one site: take it out, or \
                 crawl that site apart. For the subdomains of a site there is \
                 --include-subdomains",
                urls::normalize(url),
                seed.host_str().unwrap_or_default()
            );
            bail!(BadLine {
                number,
                is_elsewhere: true,
                text,
            });
        }
        let url = urls::normalize(url);
        if seen.insert(url.clone()) {
            found.push(url);
        }
    }
    if found.is_empty() {
        bail!("there is no URL in it");
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(text: &str) -> Result<Vec<String>> {
        let seed = Url::parse("https://ana:s3cret@a.com/blog/").unwrap();
        let urls = parse(text, &seed, &Scope::new(&seed, false))?;
        Ok(urls.into_iter().map(String::from).collect())
    }

    #[test]
    fn urls_and_paths_once_each() {
        let text = "https://a.com/x#top\n/x\n/y?b=1\n# no\nhttp://www.a.com/z\n";
        assert_eq!(
            parsed(text).unwrap(),
            [
                "https://a.com/x",
                "https://a.com/y?b=1",
                "http://www.a.com/z"
            ]
        );
    }

    #[test]
    fn anything_else_is_an_error() {
        for (text, said) in [
            ("", "no URL"),
            (
                "/a\na.com/b",
                "line 2: 'a.com/b' is not a URL such as https://a.com/about",
            ),
            ("mailto:me@a.com", "line 1"),
            ("//b.com/x", "line 1"),
            (
                "/a\n\nhttps://b.com/x",
                "line 3: https://b.com/x is not on a.com",
            ),
        ] {
            let error = parsed(text).unwrap_err().to_string();
            assert!(error.contains(said), "'{said}' not in: {error}");
        }
    }
}
