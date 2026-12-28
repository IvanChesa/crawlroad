//! The crawls that are kept, in a folder that a person can understand, copy
//! or empty without this program:
//!
//! ```text
//! Crawlroad/
//!   example.com/
//!     2026-12-27 12.30.05/
//!       crawl.json.gz    the crawl, as `--output` writes it, compressed
//!       summary.json     what a list tells of it: made again if it is not there
//!       notes.json       what the person has written and looked at
//! ```
//!
//! A folder inside the one of a site that has a `crawl.json` or a
//! `crawl.json.gz` is a crawl, also if somebody put it there by hand. Anything
//! else is not ours and is not touched. Links are not followed: what they lead
//! to can be anywhere.
//!
//! A crawl is written under a name that ends in `.part`, and takes its own when
//! nothing is missing. From outside it is named by its identifier, that is
//! looked for among the ones there are and never made into a path.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use anyhow::{Context, anyhow, bail};
use chrono::DateTime;
use flate2::write::GzEncoder;
use serde::{Deserialize, Serialize};

use crate::BRAND;
use crate::diff::{self, Side};
use crate::saved::{self, Saved};

mod bin;
mod brief;
mod names;

pub use brief::{Brief, Change, Found, Mark, Said};
pub(crate) use names::fingerprint;
pub use names::site;

const SUMMARY: &str = "summary.json";
const NOTES: &str = "notes.json";
/// Notes that could not be understood, set aside when others were written.
const DAMAGED: &str = "notes.damaged.json";

/// What this program writes in the folder of a crawl.
const OURS: [&str; 5] = [saved::PACKED_FILE, saved::FILE, SUMMARY, NOTES, DAMAGED];

/// The two small files of a crawl never get to this. A larger one is not ours.
const SMALL: u64 = 4 << 20;

/// The longest note, in characters.
pub const NOTE_MAX: usize = 200;

const NOTES_VERSION: u32 = 1;

/// The folder of the kept crawls.
pub struct Kept {
    root: PathBuf,
    recycle: fn(&Path) -> anyhow::Result<()>,
    /// One change at a time to the small files.
    writing: Mutex<()>,
    /// The crawls that could not be read, so as not to try again and again.
    failed: Mutex<HashMap<PathBuf, (Mark, String)>>,
    /// Crawls and the ones before them that could not be compared.
    apart: Mutex<HashSet<(String, String)>>,
}

/// A crawl in the list.
#[derive(Debug, Clone)]
pub struct Crawl {
    /// Sixteen hexadecimal digits, from the names of its folders.
    pub id: String,
    pub path: PathBuf,
    /// The site it is of: `example.com`.
    pub site: String,
    /// What its folder takes.
    pub bytes: u64,
    pub brief: Brief,
    pub notes: Notes,
    /// The crawl of the same site to compare it with, if there is any before.
    pub previous: Option<String>,
}

impl Crawl {
    /// What changed since [`Crawl::previous`], if it is known already.
    pub fn change(&self) -> Option<&Change> {
        let change = self.brief.change.as_ref();
        change.filter(|change| Some(&change.since) == self.previous.as_ref())
    }

    /// How many of the rules that found something have been looked at.
    pub fn looked_at(&self) -> usize {
        let found = self.brief.problems.iter();
        found
            .filter(|found| self.notes.looked_at.contains(&found.code))
            .count()
    }
}

/// A folder with a `crawl.json` that cannot be read.
#[derive(Debug, Clone)]
pub struct Unreadable {
    /// The names of its two folders: `example.com/2026-12-27 12.30.05`.
    pub folder: String,
    pub bytes: u64,
    pub why: String,
}

#[derive(Debug, Clone, Default)]
pub struct Listing {
    /// By site, and the last one first.
    pub crawls: Vec<Crawl>,
    pub unreadable: Vec<Unreadable>,
    /// Folders with a crawl that nobody has opened yet: [`Kept::catch_up`]
    /// does it.
    pub pending: Vec<String>,
}

impl Listing {
    pub fn get(&self, id: &str) -> Option<&Crawl> {
        self.crawls.iter().find(|crawl| crawl.id == id)
    }

    pub fn bytes(&self) -> u64 {
        let crawls = self.crawls.iter().map(|crawl| crawl.bytes);
        crawls.chain(self.unreadable.iter().map(|u| u.bytes)).sum()
    }
}

/// What the person has written in a crawl.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notes {
    v: u32,
    #[serde(default)]
    pub note: String,
    /// The codes of the rules whose problems have been looked at.
    #[serde(default)]
    pub looked_at: BTreeSet<String>,
}

/// What changes in the notes of a crawl. What is not here stays as it was, so
/// two pages can write at the same time.
#[derive(Debug, Clone, Default)]
pub struct Edit {
    pub note: Option<String>,
    /// Rules that have been looked at, or that have not after all.
    pub looked_at: BTreeMap<String, bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    ToTheRecycleBin,
    /// It cannot be undone: only if the person has said so.
    Forever,
}

/// Why something could not be done with a kept crawl.
#[derive(Debug)]
pub enum Problem {
    /// There is no crawl with this identifier.
    NotFound,
    /// The file is not a crawl, or it is damaged.
    Unreadable(anyhow::Error),
    /// The same crawl is already there: its identifier.
    AlreadyKept(String),
    /// The crawl has no problem of this rule.
    UnknownRule(String),
    /// It could not go to the Recycle Bin, and it is where it was.
    NotRecycled(anyhow::Error),
    /// The disk.
    Failed(anyhow::Error),
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Problem::NotFound => write!(f, "that crawl is not in the folder"),
            Problem::AlreadyKept(_) => write!(f, "that crawl is already in the folder"),
            Problem::UnknownRule(code) => write!(f, "the crawl has no problem of {code:?}"),
            Problem::NotRecycled(why) => {
                write!(f, "it could not be moved to the Recycle Bin: {why:#}")
            }
            Problem::Unreadable(why) | Problem::Failed(why) => write!(f, "{why:#}"),
        }
    }
}

impl std::error::Error for Problem {}

impl From<anyhow::Error> for Problem {
    fn from(error: anyhow::Error) -> Self {
        Problem::Failed(error)
    }
}

/// A folder with a crawl in it.
struct Place {
    /// `example.com/2026-12-27 12.30.05`
    folder: String,
    path: PathBuf,
    mark: Mark,
}

impl Place {
    fn id(&self) -> String {
        format!("{:016x}", names::fingerprint(&self.folder))
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Kept {
    /// The crawls in `root`. Nothing is made until there is one to keep.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self::with_bin(root, bin::recycle)
    }

    /// The same, with something else in the place of the Recycle Bin.
    pub fn with_bin(root: impl Into<PathBuf>, recycle: fn(&Path) -> anyhow::Result<()>) -> Self {
        Self {
            root: root.into(),
            recycle,
            writing: Mutex::default(),
            failed: Mutex::default(),
            apart: Mutex::default(),
        }
    }

    /// `Crawlroad`, in the folder of the user.
    pub fn default_folder() -> Option<PathBuf> {
        let home = std::env::home_dir().filter(|home| home.is_absolute())?;
        Some(home.join(BRAND))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The folder of the site of `seed`, that may not be there. A
    /// `crawlroad.toml` in it is of that site.
    pub fn site_folder(&self, seed: &str) -> PathBuf {
        self.root.join(names::site_folder(seed))
    }

    // ------------------------------------------------------------- reading

    /// What there is. It only opens the small files, so it takes as long with
    /// large crawls as with small ones.
    pub fn list(&self) -> anyhow::Result<Listing> {
        let mut listing = Listing::default();
        for place in self.places()? {
            let bytes = size_of(&place.path);
            if let Some((mark, why)) = locked(&self.failed).get(&place.path)
                && *mark == place.mark
            {
                listing.unreadable.push(Unreadable {
                    folder: place.folder,
                    bytes,
                    why: why.clone(),
                });
                continue;
            }
            let small = read_small(&place.path.join(SUMMARY));
            let brief = small.and_then(|text| Brief::read(&text, &place.mark));
            let Some(brief) = brief else {
                listing.pending.push(place.folder);
                continue;
            };
            listing.crawls.push(Crawl {
                id: place.id(),
                site: names::site(&brief.seed).unwrap_or_default(),
                notes: read_notes(&place.path).unwrap_or_default(),
                path: place.path,
                bytes,
                brief,
                previous: None,
            });
        }
        let crawls = &mut listing.crawls;
        crawls.sort_by_cached_key(|crawl| {
            let started = DateTime::parse_from_rfc3339(&crawl.brief.started).ok();
            let last_first = std::cmp::Reverse((started, crawl.path.clone()));
            (crawl.site.clone(), last_first)
        });
        for i in 0..crawls.len() {
            crawls[i].previous = previous(&crawls[i], &crawls[i + 1..]);
        }
        Ok(listing)
    }

    fn places(&self) -> anyhow::Result<Vec<Place>> {
        let mut places = Vec::new();
        let unusable = || format!("could not read the folder {}", self.root.display());
        let sites = match fs::read_dir(&self.root) {
            Ok(sites) => sites,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(places),
            Err(error) => return Err(error).with_context(unusable),
        };
        for site in sites {
            let site = site.with_context(unusable)?;
            for crawl in folders_in(&site) {
                let name = crawl.file_name().to_string_lossy().into_owned();
                if name.ends_with(names::PART) {
                    continue;
                }
                let path = crawl.path();
                let file = [saved::FILE, saved::PACKED_FILE].map(|name| path.join(name));
                if let Some(mark) = file.iter().find_map(|file| Mark::of(file)) {
                    let folder = format!("{}/{name}", site.file_name().to_string_lossy());
                    places.push(Place { folder, path, mark });
                }
            }
        }
        Ok(places)
    }

    /// Open the crawls that have no summary, or have an old one, and compare
    /// the last of each site with the one before. It can take a while: it asks
    /// `go_on` before each one.
    pub fn catch_up(&self, go_on: impl Fn() -> bool) -> anyhow::Result<()> {
        for place in self.places()? {
            let small = read_small(&place.path.join(SUMMARY));
            let is_done = small.is_some_and(|text| Brief::read(&text, &place.mark).is_some());
            let failed = locked(&self.failed);
            if is_done || failed.get(&place.path).is_some_and(|f| f.0 == place.mark) {
                continue;
            }
            drop(failed);
            if !go_on() {
                return Ok(());
            }
            self.make_summary(&place);
        }
        let listing = self.list()?;
        let mut site = None;
        for crawl in &listing.crawls {
            if site == Some(&crawl.site) {
                continue;
            }
            site = Some(&crawl.site);
            let Some(before) = crawl.previous.as_ref().and_then(|id| listing.get(id)) else {
                continue;
            };
            let pair = (crawl.id.clone(), before.id.clone());
            if crawl.change().is_some() || locked(&self.apart).contains(&pair) {
                continue;
            }
            if !go_on() {
                return Ok(());
            }
            if self.compare(crawl, before).is_err() {
                locked(&self.apart).insert(pair);
            }
        }
        Ok(())
    }

    fn make_summary(&self, place: &Place) {
        match saved::read(&place.path.join(&place.mark.name)) {
            Ok(saved) => {
                let brief = Brief::new(&saved, place.mark.clone());
                let _one = locked(&self.writing);
                if let Err(error) = replace(&place.path, SUMMARY, &brief) {
                    let why = format!("its summary could not be written: {error}");
                    self.failed_with(place, why);
                }
            }
            Err(error) => {
                // The name of the file says nothing new.
                self.failed_with(place, format!("{:#}", error.root_cause()));
            }
        }
    }

    fn failed_with(&self, place: &Place, why: String) {
        let what = (place.mark.clone(), why);
        locked(&self.failed).insert(place.path.clone(), what);
    }

    fn compare(&self, crawl: &Crawl, before: &Crawl) -> anyhow::Result<()> {
        let was = Side::new(saved::read(&before.path.join(&before.brief.file.name))?);
        let now = Side::new(saved::read(&crawl.path.join(&crawl.brief.file.name))?);
        let diff = diff::compare(&was, &now)?;
        let mut brief = crawl.brief.clone();
        brief.change = Some(Change::new(before.id.clone(), &diff));
        let _one = locked(&self.writing);
        Ok(replace(&crawl.path, SUMMARY, &brief)?)
    }

    fn find(&self, id: &str) -> Result<Place, Problem> {
        let mut found = self.places()?.into_iter().filter(|p| p.id() == id);
        match (found.next(), found.next()) {
            (Some(place), None) => Ok(place),
            // With two there is no way to know which one.
            _ => Err(Problem::NotFound),
        }
    }

    /// Where the file of a crawl is.
    pub fn file(&self, id: &str) -> Result<PathBuf, Problem> {
        let place = self.find(id)?;
        Ok(place.path.join(&place.mark.name))
    }

    pub fn read(&self, id: &str) -> Result<Saved<'static>, Problem> {
        saved::read(&self.file(id)?).map_err(Problem::Unreadable)
    }

    // ------------------------------------------------------------- writing

    /// Keep a crawl, and give its identifier.
    pub fn keep(&self, saved: &Saved) -> Result<String, Problem> {
        self.write(saved, |out| Ok(saved.write_packed(out)?))
    }

    /// Keep a crawl that was made on the command line, from what its
    /// `crawl.json` has.
    pub fn add(&self, bytes: &[u8]) -> Result<String, Problem> {
        let saved = saved::from_bytes(bytes).map_err(Problem::Unreadable)?;
        for place in self.places()? {
            let crawl = &saved.crawl;
            let is_it = |brief: Brief| (brief.seed, brief.started) == same_as(crawl);
            let small = read_small(&place.path.join(SUMMARY));
            let brief = small.and_then(|text| Brief::read(&text, &place.mark));
            let brief = brief.or_else(|| {
                let other = saved::read(&place.path.join(&place.mark.name)).ok()?;
                Some(Brief::new(&other, place.mark.clone()))
            });
            if brief.is_some_and(is_it) {
                return Err(Problem::AlreadyKept(place.id()));
            }
        }
        // As it came: a later version may have written more than what is known
        // here.
        self.write(&saved, |out| {
            if saved::is_packed(bytes) {
                return Ok(out.write_all(bytes)?);
            }
            let mut packed = GzEncoder::new(out, saved::COMPRESSION);
            packed.write_all(bytes)?;
            packed.finish()?;
            Ok(())
        })
    }

    fn write(
        &self,
        saved: &Saved,
        contents: impl FnOnce(&mut BufWriter<File>) -> anyhow::Result<()>,
    ) -> Result<String, Problem> {
        let site = names::site_folder(&saved.crawl.seed);
        let dir = self.root.join(&site);
        if dir.parent() != Some(&self.root) || dir.file_name() != Some(site.as_ref()) {
            return Err(anyhow!("{site:?} is not a name for a folder").into());
        }
        fs::create_dir_all(&self.root)
            .with_context(|| format!("could not create {}", self.root.display()))?;
        let unfinished = Unfinished::new(&dir, &names::crawl_folder(&saved.crawl.started))?;
        let part = &unfinished.part;
        let write = || -> anyhow::Result<()> {
            let file = part.join(saved::PACKED_FILE);
            let mut out = BufWriter::new(File::create_new(&file)?);
            contents(&mut out)?;
            out.flush()?;
            // Some disks only say here that they are full.
            out.get_ref().sync_all()?;
            drop(out);
            let mark = Mark::of(&file).context("it is not there after being written")?;
            Ok(replace(part, SUMMARY, &Brief::new(saved, mark))?)
        };
        write().with_context(|| format!("could not write the crawl in {}", dir.display()))?;
        let name = unfinished.finish()?;
        let folder = format!("{site}/{name}");
        Ok(format!("{:016x}", names::fingerprint(&folder)))
    }

    /// Change the notes of a crawl, and give how they are now.
    pub fn edit(&self, id: &str, edit: &Edit) -> Result<Notes, Problem> {
        let place = self.find(id)?;
        let summary = read_small(&place.path.join(SUMMARY));
        let brief = summary.and_then(|text| Brief::read(&text, &place.mark));
        let brief = match brief {
            Some(brief) => brief,
            None => Brief::new(&self.read(id)?, place.mark.clone()),
        };
        // Only what is new: to take away what is not there any more is fine.
        for (code, _) in edit.looked_at.iter().filter(|(_, looked)| **looked) {
            if !brief.problems.iter().any(|found| found.code == *code) {
                return Err(Problem::UnknownRule(code.clone()));
            }
        }
        let _one = locked(&self.writing);
        let mut notes = match read_notes(&place.path) {
            Ok(notes) => notes,
            Err(_) => {
                // Somebody may still get something out of it.
                let aside = place.path.join(DAMAGED);
                fs::rename(place.path.join(NOTES), aside)
                    .context("the notes of the crawl are damaged, and could not be set aside")?;
                Notes::default()
            }
        };
        if let Some(note) = &edit.note {
            notes.note = clean(note);
        }
        for (code, looked) in &edit.looked_at {
            if *looked {
                notes.looked_at.insert(code.clone());
            } else {
                notes.looked_at.remove(code);
            }
        }
        notes.v = NOTES_VERSION;
        replace(&place.path, NOTES, &notes).context("could not write the notes of the crawl")?;
        Ok(notes)
    }

    // ------------------------------------------------------------ deleting

    pub fn delete(&self, id: &str, way: Way) -> Result<(), Problem> {
        let place = self.find(id)?;
        let _one = locked(&self.writing);
        match way {
            // The whole folder, with whatever the person has put in it: it can
            // be taken back from there.
            Way::ToTheRecycleBin => (self.recycle)(&place.path).map_err(Problem::NotRecycled)?,
            Way::Forever => remove_ours(&place.path)?,
        }
        // Only if there is nothing else in it.
        if let Some(site) = place.path.parent() {
            let _ = fs::remove_dir(site);
        }
        Ok(())
    }

    /// Take away the crawls that were left half-way by a program that was
    /// killed. Nobody else can be writing in the folder.
    pub fn clean(&self) {
        for site in fs::read_dir(&self.root).into_iter().flatten().flatten() {
            for folder in folders_in(&site) {
                if names::is_part(&folder.file_name().to_string_lossy()) {
                    let _ = remove_ours(&folder.path());
                    // It may have been made for it.
                    let _ = fs::remove_dir(site.path());
                }
            }
        }
    }
}

fn same_as(crawl: &crate::model::CrawlResult) -> (String, String) {
    (crawl.seed.clone(), crawl.started.clone())
}

/// The crawl to compare `crawl` with, among the ones of before, the last one
/// first. One that was cut says little of what is missing now: better one that
/// saw everything, even if it is older.
fn previous(crawl: &Crawl, before: &[Crawl]) -> Option<String> {
    let of_the_site = || before.iter().take_while(|other| other.site == crawl.site);
    let alike = |other: &&Crawl| other.brief.settings.mode == crawl.brief.settings.mode;
    let whole = |other: &&Crawl| other.brief.is_whole();
    let found = of_the_site()
        .find(|other| alike(other) && whole(other))
        .or_else(|| of_the_site().find(whole))
        .or_else(|| of_the_site().next())?;
    Some(found.id.clone())
}

/// The folders in another one, without the links.
fn folders_in(folder: &fs::DirEntry) -> impl Iterator<Item = fs::DirEntry> + use<> {
    let is_folder = |entry: &fs::DirEntry| entry.file_type().is_ok_and(|kind| kind.is_dir());
    let inside = is_folder(folder).then(|| fs::read_dir(folder.path()).ok());
    let entries = inside.flatten().into_iter().flatten().flatten();
    entries.filter(is_folder)
}

/// What the files of a folder take, without going into others.
fn size_of(dir: &Path) -> u64 {
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    let files = entries.filter_map(|entry| entry.metadata().ok());
    files.filter(|found| found.is_file()).map(|f| f.len()).sum()
}

fn read_small(file: &Path) -> Option<Vec<u8>> {
    let mark = Mark::of(file).filter(|mark| mark.bytes <= SMALL)?;
    let mut text = Vec::with_capacity(mark.bytes as usize);
    let file = File::open(file).ok()?;
    file.take(SMALL).read_to_end(&mut text).ok()?;
    Some(text)
}

/// None is not a problem; some that cannot be understood, yes.
fn read_notes(dir: &Path) -> anyhow::Result<Notes> {
    let file = dir.join(NOTES);
    if file.symlink_metadata().is_err() {
        return Ok(Notes::default());
    }
    let text = read_small(&file).context("it cannot be read")?;
    let notes: Notes = serde_json::from_slice(&text)?;
    if notes.v > NOTES_VERSION {
        bail!("a later version wrote it");
    }
    Ok(Notes {
        note: clean(&notes.note),
        ..notes
    })
}

/// One line, without what is not seen, and not too long.
fn clean(note: &str) -> String {
    let words = note.split(|c: char| c.is_whitespace() || c.is_control());
    let line: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    line.join(" ").chars().take(NOTE_MAX).collect()
}

/// Write one of the small files, whole or not at all. If it is a link, it is
/// the link that is replaced, and not what it leads to.
fn replace(dir: &Path, name: &str, contents: &impl Serialize) -> io::Result<()> {
    let part = dir.join(format!("{name}{}", names::PART));
    match fs::remove_file(&part) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let write = || {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&part)?;
        file.write_all(&serde_json::to_vec_pretty(contents)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&part, dir.join(name))
    };
    write().inspect_err(|_| drop(fs::remove_file(&part)))
}

/// Delete the files that this program writes, and the folder if there was
/// nothing else.
fn remove_ours(dir: &Path) -> anyhow::Result<()> {
    // The crawl goes first: if it cannot be deleted, nothing has been lost.
    let parts = OURS.map(|name| format!("{name}{}", names::PART));
    for name in OURS.iter().copied().chain(parts.iter().map(|name| &**name)) {
        match fs::remove_file(dir.join(name)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                let what = format!("could not delete {}", dir.join(name).display());
                return Err(anyhow!(error).context(what));
            }
            _ => {}
        }
    }
    let _ = fs::remove_dir(dir);
    Ok(())
}

/// The folder of a crawl that is being written. If it is not finished, there
/// is nothing left of it.
struct Unfinished {
    dir: PathBuf,
    name: String,
    part: PathBuf,
    is_done: bool,
}

impl Unfinished {
    /// Take the first name that is free.
    fn new(dir: &Path, name: &str) -> anyhow::Result<Self> {
        for n in 1..1000 {
            let name = names::numbered(name, n);
            // Only to save work: it says nothing of what comes next.
            if dir.join(&name).symlink_metadata().is_ok() {
                continue;
            }
            if let Some(held) = Self::hold(dir, name)? {
                return Ok(held);
            }
        }
        bail!(
            "there are too many crawls called {name} in {}",
            dir.display()
        )
    }

    /// Take this name, if it is free. Making the folder is what takes it: two
    /// programs cannot get the same one.
    fn hold(dir: &Path, name: String) -> anyhow::Result<Option<Self>> {
        let part = dir.join(format!("{name}{}", names::PART));
        let mut tries = 100;
        loop {
            make_site(dir)?;
            match patiently(|| fs::create_dir(&part)) {
                Ok(()) => break,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return Ok(None),
                // Somebody has deleted the last crawl of the site, and its
                // folder with it, since it was made.
                Err(error) if folder_was_deleted(&error) && tries > 0 => tries -= 1,
                Err(error) => {
                    return Err(error)
                        .with_context(|| format!("could not create {}", part.display()));
                }
            }
        }
        let held = Self {
            dir: dir.to_path_buf(),
            name,
            part,
            is_done: false,
        };
        // Only now, and not before: whoever had the part until a moment ago has
        // given its name to a crawl, and from here on nobody else can.
        let is_taken = dir.join(&held.name).symlink_metadata().is_ok();
        Ok((!is_taken).then_some(held))
    }

    fn finish(mut self) -> anyhow::Result<String> {
        let place = self.dir.join(&self.name);
        patiently(|| fs::rename(&self.part, &place))
            .with_context(|| format!("could not create {}", place.display()))?;
        self.is_done = true;
        Ok(std::mem::take(&mut self.name))
    }
}

impl Drop for Unfinished {
    fn drop(&mut self) {
        if !self.is_done {
            let _ = remove_ours(&self.part);
            // It may have been made for it.
            let _ = fs::remove_dir(&self.dir);
        }
    }
}

/// Make the folder of a site, if it is not there.
fn make_site(dir: &Path) -> anyhow::Result<()> {
    match patiently(|| fs::create_dir(dir)) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => {
            return Err(error).with_context(|| format!("could not create {}", dir.display()));
        }
        _ => {}
    }
    // A link would take the crawl out of here.
    match patiently(|| dir.symlink_metadata()) {
        Ok(found) if !found.is_dir() => bail!("{} is not a folder", dir.display()),
        // It was deleted in between: whoever wants to write in it will see.
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("could not read {}", dir.display())),
        Ok(_) => Ok(()),
    }
}

/// Whether something could not be made because the folder that it goes in has
/// been deleted. macOS calls that an invalid argument (`EINVAL`) while the
/// folder is still being deleted. The number, and not `InvalidInput`, which is
/// also what a path that can never be made answers.
fn folder_was_deleted(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound
        || cfg!(target_os = "macos") && error.raw_os_error() == Some(22)
}

/// On Windows a folder cannot change its name while an antivirus or an indexer
/// reads what has just been written in it, and one that is being deleted can
/// neither be made nor looked at. Both are a moment.
fn patiently<T>(act: impl Fn() -> io::Result<T>) -> io::Result<T> {
    let mut wait = std::time::Duration::from_millis(20);
    loop {
        match act() {
            Err(error)
                if cfg!(windows)
                    && error.kind() == io::ErrorKind::PermissionDenied
                    && wait.as_millis() < 1500 =>
            {
                std::thread::sleep(wait);
                wait *= 2;
            }
            done => return done,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The other one gives the name to its crawl after this one has seen that
    /// it was free, and before it takes it.
    #[test]
    fn a_name_that_was_taken_a_moment_ago_is_not_free() {
        let root = std::env::temp_dir().join(format!("crawlroad-hold-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let dir = root.join("example.com");

        let other = Unfinished::hold(&dir, "one".into()).unwrap().unwrap();
        assert!(Unfinished::hold(&dir, "one".into()).unwrap().is_none());
        fs::write(other.part.join(saved::PACKED_FILE), "a crawl").unwrap();
        other.finish().unwrap();

        assert!(Unfinished::hold(&dir, "one".into()).unwrap().is_none());
        let left: Vec<_> = fs::read_dir(&dir).unwrap().flatten().collect();
        assert_eq!(left.len(), 1, "nothing of the one that came late");
        let next = Unfinished::new(&dir, "one").unwrap();
        assert_eq!(next.finish().unwrap(), "one (2)");
        fs::remove_dir_all(&root).unwrap();
    }
}
