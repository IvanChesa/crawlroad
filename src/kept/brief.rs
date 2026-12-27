//! `summary.json`: what is told of a crawl in a list, without opening its
//! `crawl.json`. Everything in it comes from there, and can be made again.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::names;
use crate::checks::Severity;
use crate::config::Settings;
use crate::diff::{Diff, Verdict};
use crate::explanations::Lang;
use crate::report::{Summary, changes};
use crate::saved::Saved;

/// It goes up when something here changes: the ones of before are made again.
const VERSION: u32 = 1;

/// The file of a crawl, to know whether it is still the same one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    pub name: String,
    pub bytes: u64,
    /// When it was last written, in milliseconds since 1970.
    pub written: u64,
}

impl Mark {
    /// `None` if there is no such file, or it is a link or something else.
    pub fn of(file: &Path) -> Option<Self> {
        let found = file.symlink_metadata().ok().filter(|f| f.is_file())?;
        let written = found.modified().ok()?;
        let since = written.duration_since(std::time::UNIX_EPOCH);
        Some(Self {
            name: file.file_name()?.to_str()?.to_string(),
            bytes: found.len(),
            written: since.map_or(0, |time| time.as_millis() as u64),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Brief {
    v: u32,
    pub file: Mark,
    /// The version that crawled.
    pub version: String,
    pub seed: String,
    pub started: String,
    pub duration_ms: u64,
    /// It ran into its limit of URLs.
    pub truncated: bool,
    /// It was stopped.
    pub interrupted: bool,
    pub settings: Settings,
    pub summary: Summary,
    /// The rules that found something, the worst first.
    pub problems: Vec<Found>,
    /// What had changed since the crawl before, if they have been compared.
    pub change: Option<Change>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Found {
    pub code: String,
    pub severity: Severity,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Change {
    /// The identifier of the crawl it was compared with.
    pub since: String,
    pub verdict: Verdict,
    pub says: Said,
}

/// A text in every language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Said {
    pub en: String,
    pub es: String,
}

impl Change {
    pub fn new(since: String, diff: &Diff) -> Self {
        Self {
            since,
            verdict: diff.verdict,
            says: Said {
                en: changes::verdict(diff, Lang::En),
                es: changes::verdict(diff, Lang::Es),
            },
        }
    }
}

impl Brief {
    pub fn new(saved: &Saved, file: Mark) -> Self {
        let crawl = &saved.crawl;
        let mut problems: Vec<Found> = Vec::new();
        for issue in saved.issues.iter() {
            match problems.iter_mut().find(|found| found.code == issue.code) {
                Some(found) => found.count += 1,
                None => problems.push(Found {
                    code: issue.code.to_string(),
                    severity: issue.severity,
                    count: 1,
                }),
            }
        }
        problems.sort_by_key(|found| found.severity);
        Self {
            v: VERSION,
            file,
            version: saved.version.to_string(),
            seed: crawl.seed.clone(),
            started: crawl.started.clone(),
            duration_ms: crawl.duration.as_millis() as u64,
            truncated: crawl.truncated,
            interrupted: crawl.interrupted,
            settings: crawl.settings.clone(),
            summary: saved.summary.clone(),
            problems,
            change: None,
        }
    }

    /// The one in `text`, if it is of this version and of `file`.
    pub fn read(text: &[u8], file: &Mark) -> Option<Self> {
        let brief: Self = serde_json::from_slice(text).ok()?;
        let is_fine =
            brief.v == VERSION && brief.file == *file && names::site(&brief.seed).is_some();
        is_fine.then_some(brief)
    }

    /// It saw everything it had to.
    pub fn is_whole(&self) -> bool {
        !self.truncated && !self.interrupted
    }
}
