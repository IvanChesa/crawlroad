//! The addresses of the files of a crawl: a report, a table.
//!
//! The browser opens them by itself, in another tab or to save them, so they
//! cannot carry the key in a header. Each one has a secret of its own, that is
//! good for that file and for nothing else, until the program is closed.

use std::collections::VecDeque;

use super::secret::Secret;
use crate::explanations::Lang;
use crate::report;

/// The oldest ones go when there are more.
const LINKS_MAX: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    Of(report::File),
    /// What changed since another crawl, as a page and as a table.
    ChangesPage,
    ChangesTable,
    Sitemap,
}

impl What {
    pub const ALL: [(&'static str, What); 9] = [
        ("report", What::Of(report::File::Report)),
        ("pages", What::Of(report::File::Pages)),
        ("links", What::Of(report::File::Links)),
        ("issues", What::Of(report::File::Issues)),
        ("extracted", What::Of(report::File::Extracted)),
        ("crawl", What::Of(report::File::Crawl)),
        ("changes", What::ChangesPage),
        ("changes_table", What::ChangesTable),
        ("sitemap", What::Sitemap),
    ];

    pub fn named(name: &str) -> Option<Self> {
        let found = Self::ALL.iter().find(|known| known.0 == name);
        found.map(|known| known.1)
    }

    pub fn file_name(self) -> &'static str {
        match self {
            What::Of(file) => file.name(),
            What::ChangesPage => report::changes::PAGE,
            What::ChangesTable => report::changes::TABLE,
            What::Sitemap => "sitemap.xml",
        }
    }

    /// A page, that is opened in the browser. The others are always saved.
    pub fn is_page(self) -> bool {
        matches!(self, What::Of(report::File::Report) | What::ChangesPage)
    }

    pub fn needs_two(self) -> bool {
        matches!(self, What::ChangesPage | What::ChangesTable)
    }
}

#[derive(Debug, Clone)]
pub struct Link {
    pub crawl: String,
    /// The one of before, for the changes.
    pub since: Option<String>,
    pub what: What,
    pub lang: Lang,
    /// How it is saved. It comes from names that are safe already.
    pub name: String,
}

#[derive(Default)]
pub struct Links(VecDeque<(Secret, Link)>);

impl Links {
    pub fn add(&mut self, link: Link) -> Secret {
        if self.0.len() >= LINKS_MAX {
            self.0.pop_front();
        }
        let secret = Secret::new();
        self.0.push_back((secret.clone(), link));
        secret
    }

    pub fn get(&self, secret: &str) -> Option<&Link> {
        let found = self.0.iter().find(|(known, _)| known.is(secret));
        found.map(|(_, link)| link)
    }
}
