//! The folder with the crawls that are kept. Always a temporary one.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use anyhow::bail;
use crawlroad::diff::Verdict;
use crawlroad::kept::{Edit, Kept, Listing, NOTE_MAX, Problem, Way};
use crawlroad::saved::{self, Saved};
use serde_json::{Value, json};

const OLD: &[u8] = include_bytes!("files/crawl-0.1.0.json");

fn folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("kept-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Something in the place of the Recycle Bin: next to the folder.
fn bin(path: &Path) -> anyhow::Result<()> {
    let root = path.parent().unwrap().parent().unwrap();
    let bin = root.with_extension("bin");
    fs::create_dir_all(&bin)?;
    let n = fs::read_dir(&bin)?.count();
    Ok(fs::rename(path, bin.join(n.to_string()))?)
}

fn no_bin(_: &Path) -> anyhow::Result<()> {
    bail!("this disk has none")
}

fn kept(name: &str) -> Kept {
    let dir = folder(name);
    let _ = fs::remove_dir_all(dir.with_extension("bin"));
    // Nobody made it before.
    fs::remove_dir(&dir).unwrap();
    Kept::with_bin(dir, bin)
}

/// A crawl of `seed` on a day of December, with something else changed.
fn crawl(seed: &str, day: u32, change: impl FnOnce(&mut Value)) -> Saved<'static> {
    saved::from_bytes(&crawl_text(seed, day, change)).unwrap()
}

fn crawl_text(seed: &str, day: u32, change: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut json: Value = serde_json::from_slice(OLD).unwrap();
    json["crawl"]["seed"] = json!(seed);
    json["crawl"]["started"] = json!(format!("2026-12-{day:02}T09:05:07+01:00"));
    json["crawl"]["truncated"] = json!(false);
    json["crawl"]["interrupted"] = json!(false);
    change(&mut json);
    serde_json::to_vec(&json).unwrap()
}

fn same(_: &mut Value) {}

/// Every file and folder under `dir`, with what it has.
fn tree(dir: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    fn walk(dir: &Path, name: &str, all: &mut BTreeMap<String, Option<Vec<u8>>>) {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = format!("{name}/{}", entry.file_name().to_string_lossy());
            let kind = entry.file_type().unwrap();
            if kind.is_dir() {
                walk(&entry.path(), &name, all);
                all.insert(name, None);
            } else if kind.is_file() {
                all.insert(name, Some(fs::read(entry.path()).unwrap()));
            } else {
                all.insert(name, None);
            }
        }
    }
    let mut all = BTreeMap::new();
    walk(dir, "", &mut all);
    all
}

fn names(dir: &Path) -> Vec<String> {
    tree(dir).into_keys().collect()
}

fn all(kept: &Kept) -> Listing {
    kept.catch_up(|| true).unwrap();
    let listing = kept.list().unwrap();
    assert!(listing.pending.is_empty(), "{:?}", listing.pending);
    listing
}

#[test]
fn a_crawl_is_kept_in_a_folder_that_can_be_understood() {
    let kept = kept("plain");
    assert!(kept.list().unwrap().crawls.is_empty());
    assert!(!kept.root().exists(), "looking makes nothing");

    let first = crawl("https://www.example.com/", 3, same);
    let id = kept.keep(&first).unwrap();
    assert_eq!(id.len(), 16);
    assert_eq!(
        names(kept.root()),
        [
            "/example.com",
            "/example.com/2026-12-03 09.05.07",
            "/example.com/2026-12-03 09.05.07/crawl.json.gz",
            "/example.com/2026-12-03 09.05.07/summary.json",
        ]
    );

    let listing = kept.list().unwrap();
    let one = listing.get(&id).unwrap();
    assert_eq!((listing.crawls.len(), listing.pending.len()), (1, 0));
    assert_eq!(one.site, "example.com");
    assert_eq!(one.brief.seed, "https://www.example.com/");
    assert_eq!(one.brief.version, "0.1.0");
    assert_eq!(one.brief.summary.urls, first.crawl.pages.len());
    let count: usize = one.brief.problems.iter().map(|found| found.count).sum();
    assert_eq!(count, first.issues.len());
    assert!(one.brief.problems.is_sorted_by_key(|found| found.severity));
    assert_eq!((one.previous.as_ref(), one.looked_at()), (None, 0));
    let files = tree(&one.path);
    let size: usize = files.values().flatten().map(Vec::len).sum();
    assert_eq!((one.bytes, listing.bytes()), (size as u64, size as u64));

    // It is the same crawl.
    let text = |saved: &Saved| {
        let mut text = Vec::new();
        saved.write(&mut text).unwrap();
        text
    };
    assert!(text(&kept.read(&id).unwrap()) == text(&first));
    assert!(matches!(
        kept.read("0000000000000000"),
        Err(Problem::NotFound)
    ));

    // Two at the same second do not take the place of each other.
    let again = kept.keep(&first).unwrap();
    assert_ne!(id, again);
    assert!(
        kept.root()
            .join("example.com/2026-12-03 09.05.07 (2)")
            .is_dir()
    );
    fs::remove_dir_all(kept.root()).unwrap();
}

/// Each one goes on keeping, because what is difficult is that one starts when
/// another one is ending.
#[test]
fn many_at_once_do_not_get_in_the_way_of_each_other() {
    let kept = kept("many");
    let one = crawl("https://example.com/", 3, same);
    let keep = || {
        (0..15)
            .map(|_| kept.keep(&one).unwrap())
            .collect::<Vec<_>>()
    };
    let ids: BTreeSet<String> = std::thread::scope(|scope| {
        let all: Vec<_> = (0..8).map(|_| scope.spawn(keep)).collect();
        let each = all.into_iter().flat_map(|one| one.join().unwrap());
        each.collect()
    });
    assert_eq!(ids.len(), 8 * 15);
    assert_eq!(kept.list().unwrap().crawls.len(), 8 * 15);
    fs::remove_dir_all(kept.root()).unwrap();
}

/// Deleting the last crawl of a site takes the folder of the site away, and
/// there may be another crawl of it that is ending.
#[test]
fn a_site_that_is_deleted_does_not_take_what_is_being_kept() {
    let kept = kept("site-deleted");
    let one = crawl("https://example.com/", 3, same);
    let keep_and_delete = || {
        let each = (0..100).map(|_| kept.delete(&kept.keep(&one)?, Way::Forever));
        each.filter_map(Result::err).collect::<Vec<_>>()
    };
    let lost: Vec<Problem> = std::thread::scope(|scope| {
        let all = [(); 2].map(|()| scope.spawn(keep_and_delete));
        let each = all.into_iter().flat_map(|one| one.join().unwrap());
        each.collect()
    });
    assert!(lost.is_empty(), "{} lost: {}", lost.len(), lost[0]);
    fs::remove_dir_all(kept.root()).unwrap();
}

/// The one of before is the last one that saw everything, as in the mockup: a
/// crawl that was cut is skipped.
#[test]
fn each_crawl_is_compared_with_the_right_one() {
    let kept = kept("previous");
    let shop = "https://shop.example/";
    let one = kept.keep(&crawl(shop, 1, same)).unwrap();
    let cut = kept
        .keep(&crawl(shop, 2, |json| {
            json["crawl"]["interrupted"] = json!(true);
        }))
        .unwrap();
    let three = kept.keep(&crawl("http://www.shop.example/", 3, same));
    let three = three.unwrap();
    let other = kept.keep(&crawl("https://shop.example:8443/", 2, same));
    let other = other.unwrap();

    let listing = kept.list().unwrap();
    let previous = |id: &str| listing.get(id).unwrap().previous.clone();
    assert_eq!(previous(&three), Some(one.clone()));
    assert_eq!(previous(&cut), Some(one.clone()));
    assert_eq!((previous(&one), previous(&other)), (None, None));
    let order: Vec<_> = listing.crawls.iter().map(|crawl| &crawl.id).collect();
    assert_eq!(order, [&three, &cut, &one, &other], "the last one first");
    assert!(listing.get(&three).unwrap().change().is_none());

    let change = |id: &str| all(&kept).get(id).unwrap().change().cloned();
    let said = change(&three).unwrap();
    assert_eq!((said.since, said.verdict), (one.clone(), Verdict::Same));
    assert_eq!(said.says.en, "Nothing has changed.");
    assert_eq!(said.says.es, "No ha cambiado nada.");

    // Without that one there is another to compare with, and what was said
    // does not go for it.
    kept.delete(&one, Way::ToTheRecycleBin).unwrap();
    let listing = kept.list().unwrap();
    let last = listing.get(&three).unwrap();
    assert_eq!((last.previous.as_ref(), last.change()), (Some(&cut), None));
    assert_eq!(change(&three).unwrap().since, cut);
    fs::remove_dir_all(kept.root()).unwrap();
}

#[test]
fn a_summary_that_is_missing_or_old_is_made_again() {
    let kept = kept("summary");
    let id = kept.keep(&crawl("https://a.com/", 1, same)).unwrap();
    let dir = kept.list().unwrap().get(&id).unwrap().path.clone();
    let summary = dir.join("summary.json");
    let good = fs::read(&summary).unwrap();

    let old = String::from_utf8(good.clone()).unwrap();
    let old = old.replacen("\"v\": 1", "\"v\": 0", 1);
    let mut foreign: Value = serde_json::from_slice(&good).unwrap();
    foreign["seed"] = json!("not an address");
    let cases: [Option<Vec<u8>>; 5] = [
        None,
        Some(Vec::new()),
        Some(good[..good.len() / 2].to_vec()),
        Some(old.into_bytes()),
        Some(foreign.to_string().into_bytes()),
    ];
    for case in cases {
        match &case {
            Some(text) => fs::write(&summary, text).unwrap(),
            None => fs::remove_file(&summary).unwrap(),
        }
        let listing = kept.list().unwrap();
        assert_eq!((listing.crawls.len(), listing.pending.len()), (0, 1));
        // It stops when it is told to, and goes on another time.
        kept.catch_up(|| false).unwrap();
        assert_eq!(kept.list().unwrap().pending.len(), 1);
        assert!(all(&kept).get(&id).is_some());
        assert_eq!(fs::read(&summary).unwrap(), good);
    }

    // The crawl was changed for another one, not compressed.
    fs::remove_file(dir.join("crawl.json.gz")).unwrap();
    let text = crawl_text("https://a.com/other", 1, same);
    fs::write(dir.join("crawl.json"), text).unwrap();
    assert_eq!(kept.list().unwrap().pending.len(), 1);
    let brief = &all(&kept).crawls[0].brief;
    assert_eq!(brief.seed, "https://a.com/other");
    fs::remove_dir_all(kept.root()).unwrap();
}

/// What is damaged is told and what is not ours is not, and nothing of it
/// changes.
#[test]
fn what_is_damaged_or_foreign_breaks_nothing() {
    let kept = kept("damaged");
    let good = kept.keep(&crawl("https://a.com/", 1, same)).unwrap();
    let whole = fs::read(kept.file(&good).unwrap()).unwrap();
    let root = kept.root();
    let write = |path: &str, contents: &[u8]| {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    };
    write("a.com/cut/crawl.json.gz", &whole[..whole.len() / 2]);
    write("a.com/empty/crawl.json", b"");
    write(
        "b.com/foreign/crawl.json",
        br#"{"name": "another program"}"#,
    );
    let later = br#"{"tool": "crawlroad", "version": "9.0.0", "format": 99}"#;
    write("b.com/later/crawl.json", later);
    let foreign = [
        "crawl.json",
        "a.com/crawl.json",
        "a.com/crawlroad.toml",
        "holidays/beach/photo.jpg",
        "deep/er/still/crawl.json",
        "a.com/2026-12-01 10.00.00.part/photo.jpg",
        "c.com/holidays.part/crawl.json",
    ];
    for path in foreign {
        write(path, b"mine");
    }
    fs::create_dir_all(root.join("a.com/odd/crawl.json")).unwrap();
    fs::create_dir_all(root.join("nothing here")).unwrap();
    let before = tree(root);

    let listing = kept.list().unwrap();
    assert_eq!((listing.crawls.len(), listing.pending.len()), (1, 4));
    let listing = all(&kept);
    assert_eq!(listing.crawls.len(), 1);
    let mut why: Vec<_> = listing
        .unreadable
        .iter()
        .map(|one| (one.folder.as_str(), one.why.as_str()))
        .collect();
    why.sort();
    assert_eq!(why[0].0, "a.com/cut");
    assert_eq!(why[0].1, "it is not complete: the file ends half-way");
    assert_eq!(why[1], ("a.com/empty", "it is empty"));
    assert_eq!(why[2].1, "it is not a crawl of Crawlroad");
    assert!(why[3].1.contains("format 99"), "{why:?}");
    kept.clean();
    assert!(tree(root) == before, "nothing has been touched");

    // One that is mended is read again.
    fs::write(root.join("a.com/cut/crawl.json.gz"), &whole).unwrap();
    assert_eq!(all(&kept).crawls.len(), 2);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_folder_that_is_a_file_is_an_error() {
    let dir = folder("file");
    let file = dir.join("Crawlroad");
    fs::write(&file, "mine").unwrap();
    let kept = Kept::with_bin(&file, bin);
    assert!(kept.list().is_err());
    assert!(matches!(
        kept.keep(&crawl("https://a.com/", 1, same)),
        Err(Problem::Failed(_))
    ));
    assert_eq!(fs::read(&file).unwrap(), b"mine");
    fs::remove_dir_all(dir).unwrap();
}

/// Whatever the address, there is one folder of a site with one of a crawl.
#[test]
fn nothing_is_written_outside() {
    let dir = folder("hostile");
    let root = dir.join("inside/Crawlroad");
    let kept = Kept::with_bin(&root, bin);
    let long = format!("https://{}com/", "abcdefghi.".repeat(20));
    let seeds = [
        "https://con/",
        "https://aux.com:8080/",
        "https://com1/",
        "http://[2001:db8::1]:8080/",
        "http://[fe80::1]/",
        "https://例え.テスト/",
        "https://☃.net/",
        "https://a.com./",
        "https://..%2f..%2fa/",
        "https://$HOME/",
        "https://a`b.com/",
        "https://a'b;c.com/",
        "https://%2e%2e/",
        &long,
    ];
    let valid: Vec<_> = seeds
        .into_iter()
        .filter(|seed| url::Url::parse(seed).is_ok_and(|url| url.has_host()))
        .collect();
    assert!(valid.len() > 9);
    for seed in &valid {
        let id = kept.keep(&crawl(seed, 1, same)).unwrap();
        assert_eq!(kept.read(&id).unwrap().crawl.seed, *seed);
    }
    for (day, started) in ["../../../x", "", "C:\\x", "2026-12-01T10:00:00.5Z"]
        .iter()
        .enumerate()
    {
        let one = crawl("https://a.com/", day as u32 + 1, |json| {
            json["crawl"]["started"] = json!(started);
        });
        kept.keep(&one).unwrap();
    }
    let listing = kept.list().unwrap();
    assert_eq!(listing.crawls.len(), valid.len() + 4);
    for path in names(&dir) {
        assert!("/inside/Crawlroad".starts_with(&path) || path.starts_with("/inside/Crawlroad/"));
        assert!(path.split('/').count() <= 6, "{path}");
    }
    // And all of them can be deleted.
    for crawl in listing.crawls {
        kept.delete(&crawl.id, Way::Forever).unwrap();
    }
    assert_eq!(names(&dir), ["/inside", "/inside/Crawlroad"]);
    fs::remove_dir_all(dir).unwrap();
}

fn link_to_folder(at: &Path, to: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(to, at).unwrap();
    #[cfg(windows)]
    {
        // A junction, that anybody can make.
        let made = Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            // It takes a `/` for an option.
            .args([at, to].map(|path| path.to_string_lossy().replace('/', "\\")))
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
    }
}

#[test]
fn links_are_not_followed() {
    let dir = folder("links");
    let outside = Kept::with_bin(dir.join("outside"), bin);
    let theirs = outside.keep(&crawl("https://a.com/", 1, same)).unwrap();
    let kept = Kept::with_bin(dir.join("Crawlroad"), bin);
    let mine = kept.keep(&crawl("https://b.com/", 1, same)).unwrap();
    // The folder of a site and the one of a crawl lead to another place.
    link_to_folder(
        &kept.root().join("a.com"),
        &dir.join("outside").join("a.com"),
    );
    let theirs = outside.list().unwrap().get(&theirs).unwrap().path.clone();
    link_to_folder(&kept.root().join("b.com/linked"), &theirs);
    let before = tree(outside.root());

    let listing = all(&kept);
    assert_eq!(listing.crawls.len(), 1);
    assert_eq!(listing.crawls[0].id, mine);
    kept.clean();
    let error = kept.keep(&crawl("https://a.com/", 2, same)).unwrap_err();
    assert!(error.to_string().ends_with("is not a folder"), "{error}");
    kept.delete(&mine, Way::Forever).unwrap();
    assert!(tree(outside.root()) == before);

    #[cfg(unix)]
    {
        // Nor the ones of files: the notes of a crawl that came from somebody.
        let mine = kept.keep(&crawl("https://c.com/", 1, same)).unwrap();
        let path = kept.list().unwrap().get(&mine).unwrap().path.clone();
        let target = dir.join("precious");
        fs::write(&target, "precious").unwrap();
        for name in ["notes.json", "notes.json.part"] {
            std::os::unix::fs::symlink(&target, path.join(name)).unwrap();
        }
        let edit = Edit {
            note: Some("hello".into()),
            ..Edit::default()
        };
        kept.edit(&mine, &edit).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"precious");
        assert_eq!(all(&kept).get(&mine).unwrap().notes.note, "hello");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn notes_stay_beside_the_crawl() {
    let kept = kept("notes");
    let id = kept.keep(&crawl("https://a.com/", 1, same)).unwrap();
    let one = kept.list().unwrap().get(&id).unwrap().clone();
    let codes: Vec<String> = one.brief.problems.iter().map(|f| f.code.clone()).collect();
    let look = |code: &str, looked| Edit {
        note: None,
        looked_at: [(code.to_string(), looked)].into(),
    };

    // Two pages that do not know of each other.
    kept.edit(&id, &look(&codes[0], true)).unwrap();
    kept.edit(&id, &look(&codes[1], true)).unwrap();
    let write = |note: String| {
        let edit = Edit {
            note: Some(note),
            ..Edit::default()
        };
        kept.edit(&id, &edit).unwrap().note
    };
    assert_eq!(
        write("  After\n the\u{7} «move» 🦀 ".into()),
        "After the «move» 🦀"
    );
    let one = kept.list().unwrap().get(&id).unwrap().clone();
    assert_eq!(
        (one.looked_at(), &*one.notes.note),
        (2, "After the «move» 🦀")
    );
    kept.edit(&id, &look(&codes[1], false)).unwrap();
    assert_eq!(kept.list().unwrap().get(&id).unwrap().looked_at(), 1);
    assert_eq!(write("é".repeat(5000)).chars().count(), NOTE_MAX);

    for code in ["thin-content", "../x", "no-such-rule"] {
        let error = kept.edit(&id, &look(code, true)).unwrap_err();
        assert!(matches!(error, Problem::UnknownRule(_)), "{error}");
        kept.edit(&id, &look(code, false)).unwrap();
    }
    let nowhere = kept.edit("../../etc", &Edit::default());
    assert!(matches!(nowhere, Err(Problem::NotFound)));

    // Another summary does not lose them, and they do not lose the summary.
    fs::remove_file(one.path.join("summary.json")).unwrap();
    assert_eq!(all(&kept).get(&id).unwrap().looked_at(), 1);

    // If they are damaged they are kept aside, and not lost.
    fs::write(one.path.join("notes.json"), "{\"v\": 1, \"no").unwrap();
    assert_eq!(kept.list().unwrap().get(&id).unwrap().notes.note, "");
    assert_eq!(write("again".into()), "again");
    let aside = fs::read(one.path.join("notes.damaged.json")).unwrap();
    assert_eq!(aside, b"{\"v\": 1, \"no");
    fs::remove_dir_all(kept.root()).unwrap();
}

#[test]
fn deleting_does_not_lose_anything_by_surprise() {
    let dir = folder("delete");
    let kept = Kept::with_bin(dir.join("Crawlroad"), no_bin);
    let one = kept.keep(&crawl("https://a.com/", 1, same)).unwrap();
    let two = kept.keep(&crawl("https://a.com/", 2, same)).unwrap();
    let mine = |id: &str| {
        let path = &kept.list().unwrap().get(id).unwrap().path.join("mine.txt");
        fs::write(path, "mine").unwrap();
    };
    mine(&two);
    let before = tree(kept.root());
    let error = kept.delete(&one, Way::ToTheRecycleBin).unwrap_err();
    assert!(matches!(error, Problem::NotRecycled(_)));
    assert!(error.to_string().ends_with("this disk has none"));
    assert!(tree(kept.root()) == before, "nothing has been deleted");

    kept.delete(&one, Way::Forever).unwrap();
    // What this program did not write is not deleted for ever.
    kept.delete(&two, Way::Forever).unwrap();
    assert!(kept.list().unwrap().crawls.is_empty());
    assert_eq!(
        names(kept.root()),
        [
            "/a.com",
            "/a.com/2026-12-02 09.05.07",
            "/a.com/2026-12-02 09.05.07/mine.txt"
        ]
    );
    for id in [&*one, "", "..", "a.com/2026-12-02 09.05.07"] {
        for way in [Way::ToTheRecycleBin, Way::Forever] {
            assert!(matches!(kept.delete(id, way), Err(Problem::NotFound)));
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

/// The Recycle Bin of this computer. What goes in is taken out of it again.
#[test]
fn a_crawl_goes_to_the_real_recycle_bin() {
    let root = folder("real-bin").join("Crawlroad");
    let kept = Kept::new(&root);
    // Its own name, to tell it from what another run may have left there.
    let site = format!("test-{}.example", std::process::id());
    let seed = format!("https://{site}/");
    let id = kept.keep(&crawl(&seed, 1, same)).unwrap();
    let path = kept.list().unwrap().get(&id).unwrap().path.clone();
    kept.delete(&id, Way::ToTheRecycleBin).unwrap();
    assert!(!path.exists());
    assert!(root.exists() && !root.join(&site).exists());

    #[cfg(not(target_os = "macos"))]
    {
        use trash::os_limited::{list, purge_all, restore_all};
        let ours = || {
            let mut items = list().unwrap();
            items.retain(|item| item.original_path() == path);
            items
        };
        let items = ours();
        assert_eq!(items.len(), 1, "it is there");
        // The desktop makes the folder of the site again by itself.
        fs::create_dir(path.parent().unwrap()).unwrap();
        restore_all(items).unwrap();
        assert_eq!(kept.list().unwrap().crawls[0].id, id, "it can come back");
        kept.delete(&id, Way::ToTheRecycleBin).unwrap();
        purge_all(ours()).unwrap();
    }
    fs::remove_dir_all(root.parent().unwrap()).unwrap();
}

#[test]
fn a_crawl_of_the_command_line_can_be_added() {
    let kept = kept("add");
    let id = kept.add(OLD).unwrap();
    let AlreadyKept(again) = kept.add(OLD).unwrap_err() else {
        panic!("it was there");
    };
    use Problem::{AlreadyKept, Unreadable};
    assert_eq!(id, again);
    // Compressed, it is stored as it came.
    let packed = fs::read(kept.file(&id).unwrap()).unwrap();
    assert!(packed.len() < OLD.len() / 3);
    assert!(matches!(kept.add(&packed), Err(AlreadyKept(_))));
    kept.delete(&id, Way::ToTheRecycleBin).unwrap();
    let id = kept.add(&packed).unwrap();
    assert!(fs::read(kept.file(&id).unwrap()).unwrap() == packed);
    // Also if its summary is not there.
    fs::remove_file(kept.file(&id).unwrap().with_file_name("summary.json")).unwrap();
    assert!(matches!(kept.add(OLD), Err(AlreadyKept(_))));

    let before = tree(kept.root());
    for bad in [&b""[..], b"{}", b"<html>", &OLD[..999], &packed[..99]] {
        assert!(matches!(kept.add(bad), Err(Unreadable(_))));
    }
    assert!(tree(kept.root()) == before);
    fs::remove_dir_all(kept.root()).unwrap();
}

#[test]
fn the_command_line_reads_a_kept_crawl() {
    let kept = kept("command");
    let one = kept.keep(&crawl("https://a.com/", 1, same)).unwrap();
    let two = kept.keep(&crawl("https://a.com/", 2, same)).unwrap();
    let listing = kept.list().unwrap();
    let path = |id: &str| listing.get(id).unwrap().path.clone();
    let diff = |was: PathBuf, now: PathBuf| {
        let program = env!("CARGO_BIN_EXE_crawlroad");
        let run = Command::new(program)
            .arg("diff")
            .args([was, now])
            .output()
            .unwrap();
        assert!(run.status.success(), "{run:?}");
        String::from_utf8(run.stdout).unwrap()
    };
    // The folder or the file.
    for (was, now) in [
        (path(&one), path(&two)),
        (kept.file(&one).unwrap(), kept.file(&two).unwrap()),
    ] {
        assert!(diff(was, now).contains("Nothing has changed."));
    }
    fs::remove_dir_all(kept.root()).unwrap();
}

/// Set only for the program that the next test starts and kills.
const VICTIM: &str = "CRAWLROAD_TEST_KEEP_WITHOUT_END";

#[test]
fn killed_while_it_writes() {
    if let Ok(root) = std::env::var(VICTIM) {
        let kept = Kept::with_bin(root, bin);
        for day in (1..=28).cycle() {
            let id = kept.keep(&crawl("https://a.com/", day, same)).unwrap();
            let edit = Edit {
                note: Some("x".repeat(NOTE_MAX)),
                ..Edit::default()
            };
            kept.edit(&id, &edit).unwrap();
        }
    }
    let kept = kept("killed");
    let mut cut = 0;
    for turn in 0..12u64 {
        let mut victim = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "killed_while_it_writes", "--nocapture"])
            .env(VICTIM, kept.root())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        // Once it has begun, at any moment.
        let start = Instant::now();
        let seen = kept.list().map_or(0, |listing| listing.crawls.len());
        while kept.list().map_or(0, |listing| listing.crawls.len()) == seen {
            assert!(start.elapsed() < Duration::from_secs(20), "it never began");
            std::thread::sleep(Duration::from_millis(5));
        }
        std::thread::sleep(Duration::from_millis(turn * 7 % 40));
        victim.kill().unwrap();
        victim.wait().unwrap();

        let left = names(kept.root());
        cut += usize::from(left.iter().any(|name| name.ends_with(".part")));
        let listing = all(&kept);
        assert!(listing.unreadable.is_empty(), "{:?}", listing.unreadable);
        for crawl in &listing.crawls {
            let note = &crawl.notes.note;
            assert!(note.is_empty() || note.len() == NOTE_MAX);
            saved::read(&crawl.path).unwrap();
        }
        kept.clean();
        let unfinished = |name: &&String| name.ends_with(" 09.05.07.part");
        let left = names(kept.root());
        assert_eq!(left.iter().find(unfinished), None);
        assert_eq!(kept.list().unwrap().crawls.len(), listing.crawls.len());
    }
    // If this fails, the test does not test anything.
    assert!(cut > 0, "it was never killed while it was writing");
    fs::remove_dir_all(kept.root()).unwrap();
}
