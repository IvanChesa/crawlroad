//! The style sheets, scripts and fonts of the site, and who loads each one.
//!
//! They are requested when there are no pages left, once each. A page of a
//! large site loads the same files as the others, so what is kept is a file and
//! the pages it is for, not one link for each page.

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::model::{Load, LoadKind, Loaded, Page};

/// Who asks for a file.
pub enum Parent<'a> {
    /// A page, by its position in the crawl.
    Page(usize),
    Stylesheet(&'a str),
    /// The address that redirects to it.
    Redirect(&'a str),
}

struct File {
    kind: LoadKind,
    pages: Vec<usize>,
    stylesheets: BTreeSet<String>,
    redirects: BTreeSet<String>,
    /// Clicks from the start page, as if loading a file was one more: like the
    /// images. `None` when only pages that nothing links to load it.
    depth: Option<u32>,
}

#[derive(Default)]
pub struct Loads {
    files: HashMap<String, File>,
    /// The ones to look at: new, or closer to the start page than it seemed.
    news: Vec<String>,
}

impl Loads {
    /// Note that `parent` loads `load`, which is then `depth` clicks away.
    pub fn add(&mut self, load: Load, parent: Parent, depth: Option<u32>) {
        let known = self.files.contains_key(&load.url);
        let file = self.files.entry(load.url.clone()).or_insert(File {
            kind: load.kind,
            pages: Vec::new(),
            stylesheets: BTreeSet::new(),
            redirects: BTreeSet::new(),
            depth: None,
        });
        match parent {
            Parent::Page(page) => file.pages.push(page),
            Parent::Stylesheet(url) => drop(file.stylesheets.insert(url.into())),
            Parent::Redirect(url) => drop(file.redirects.insert(url.into())),
        }
        let closer = depth.is_some_and(|new| file.depth.is_none_or(|old| new < old));
        if closer {
            file.depth = depth;
        }
        if closer || !known {
            self.news.push(load.url);
        }
    }

    /// The files that were added since the last time: address, kind and depth.
    pub fn take_new(&mut self) -> Vec<(String, LoadKind, Option<u32>)> {
        let news = std::mem::take(&mut self.news).into_iter();
        news.map(|url| {
            let file = &self.files[&url];
            (url, file.kind, file.depth)
        })
        .collect()
    }

    /// The pages that need the file at `url`, whatever is in between.
    fn pages_of(&self, url: &str) -> HashSet<usize> {
        let mut pages = HashSet::new();
        let mut seen = HashSet::new();
        let mut pending = vec![url];
        while let Some(url) = pending.pop() {
            if let Some(file) = self.files.get(url)
                && seen.insert(url)
            {
                pages.extend(&file.pages);
                pending.extend(file.stylesheets.iter().map(String::as_str));
                pending.extend(file.redirects.iter().map(String::as_str));
            }
        }
        pages
    }

    /// Write down who loads each file. The pages from `first` on are there only
    /// because something loads them: their depth comes from who does.
    pub fn settle(&self, pages: &mut [Page], first: usize) {
        for at in 0..pages.len() {
            let Some(file) = self.files.get(&pages[at].url) else {
                continue;
            };
            let from = self.pages_of(&pages[at].url);
            if at >= first && pages[at].depth.is_some() {
                let closest = from.iter().filter_map(|&page| pages[page].depth).min();
                pages[at].depth = closest.map(|depth| depth + 1).or(pages[at].depth);
            }
            // The end of a redirect is not what the page asks for.
            if file.pages.is_empty() && file.stylesheets.is_empty() {
                continue;
            }
            let example = from.iter().map(|&page| &pages[page].url).min();
            pages[at].loaded = Some(Loaded {
                kind: file.kind,
                pages: from.len(),
                example: example.cloned().unwrap_or_default(),
                stylesheet: match file.pages[..] {
                    [] => file.stylesheets.first().cloned(),
                    _ => None,
                },
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(url: &str, kind: LoadKind) -> Load {
        let url = url.into();
        Load { url, kind }
    }

    fn page(url: &str, depth: Option<u32>) -> Page {
        Page {
            url: url.into(),
            internal: true,
            depth,
            ..Page::default()
        }
    }

    #[test]
    fn the_pages_behind_a_file() {
        use LoadKind::*;
        let mut loads = Loads::default();
        // Three pages; /b loads /old.css, which redirects to /main.css, and
        // that one imports /more.css, which names a font and /main.css again.
        loads.add(load("/main.css", Stylesheet), Parent::Page(0), Some(4));
        loads.add(load("/old.css", Stylesheet), Parent::Page(1), Some(2));
        loads.add(load("/main.js", Script), Parent::Page(2), None);
        assert_eq!(
            loads.take_new(),
            [
                ("/main.css".into(), Stylesheet, Some(4)),
                ("/old.css".into(), Stylesheet, Some(2)),
                ("/main.js".into(), Script, None),
            ]
        );
        loads.add(
            load("/main.css", Stylesheet),
            Parent::Redirect("/old.css"),
            Some(2),
        );
        loads.add(
            load("/more.css", Stylesheet),
            Parent::Stylesheet("/main.css"),
            Some(2),
        );
        loads.add(
            load("/main.css", Stylesheet),
            Parent::Stylesheet("/more.css"),
            Some(2),
        );
        loads.add(
            load("/a.woff2", Font),
            Parent::Stylesheet("/more.css"),
            Some(2),
        );
        let new: Vec<_> = loads.take_new().into_iter().map(|(url, ..)| url).collect();
        assert_eq!(new, ["/main.css", "/more.css", "/a.woff2"]);
        assert!(loads.take_new().is_empty());

        let mut pages = vec![
            page("/a", Some(3)),
            page("/b", Some(1)),
            page("/c", None),
            page("/main.css", Some(4)),
            page("/old.css", Some(2)),
            page("/a.woff2", Some(4)),
            page("/main.js", None),
        ];
        loads.settle(&mut pages, 3);
        let said = |at: usize| {
            let loaded = pages[at].loaded.clone().unwrap();
            (
                loaded.pages,
                loaded.example,
                loaded.stylesheet,
                pages[at].depth,
            )
        };
        assert_eq!(pages[0].loaded, None);
        assert_eq!(said(3), (2, "/a".into(), None, Some(2)));
        assert_eq!(said(4), (1, "/b".into(), None, Some(2)));
        assert_eq!(said(5), (2, "/a".into(), Some("/more.css".into()), Some(2)));
        assert_eq!(said(6), (1, "/c".into(), None, None));
    }

    #[test]
    fn the_end_of_a_redirect_is_not_what_the_page_loads() {
        let mut loads = Loads::default();
        let old = load("/old.js", LoadKind::Script);
        loads.add(old, Parent::Page(0), Some(1));
        let new = load("/new.js", LoadKind::Script);
        loads.add(new, Parent::Redirect("/old.js"), Some(1));
        let mut pages = vec![
            page("/", Some(0)),
            page("/old.js", Some(1)),
            page("/new.js", Some(1)),
        ];
        loads.settle(&mut pages, 1);
        assert!(pages[1].loaded.is_some() && pages[2].loaded.is_none());
        assert_eq!(pages[2].depth, Some(1));
    }
}
