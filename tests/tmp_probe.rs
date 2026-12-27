//! Temporary: what each call answers while somebody else deletes the folder.
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

type Seen = BTreeMap<(&'static str, String), usize>;

fn note<T>(seen: &mut Seen, what: &'static str, done: io::Result<T>) -> bool {
    let said = match &done {
        Ok(_) => "ok".into(),
        Err(error) => format!("{:?} {:?}", error.raw_os_error(), error.kind()),
    };
    *seen.entry((what, said)).or_default() += 1;
    done.is_ok()
}

fn work(site: &Path, who: usize) -> (Seen, usize) {
    let mut seen = Seen::new();
    let part = site.join(format!("{who}.part"));
    let name = site.join(format!("{who}"));
    let (mut in_a_row, mut most) = (0, 0);
    let start = std::time::Instant::now();
    while start.elapsed().as_secs() < 20 {
        note(&mut seen, "1 create site", fs::create_dir(site));
        note(&mut seen, "2 look at site", site.symlink_metadata());
        let made = fs::create_dir(&part);
        let invalid = made.as_ref().is_err_and(|e| e.raw_os_error() == Some(22));
        in_a_row = if invalid { in_a_row + 1 } else { 0 };
        most = most.max(in_a_row);
        if !note(&mut seen, "3 create part", made) {
            continue;
        }
        note(&mut seen, "4 look at a name that is not there", name.symlink_metadata());
        note(&mut seen, "5 write in part", fs::write(part.join("a"), "a"));
        if note(&mut seen, "6 rename part", fs::rename(&part, &name)) {
            note(&mut seen, "7 look at a name that is there", name.symlink_metadata());
            note(&mut seen, "8 delete the file", fs::remove_file(name.join("a")));
            note(&mut seen, "9 delete the crawl", fs::remove_dir(&name));
        } else {
            let _ = fs::remove_dir_all(&part);
        }
        note(&mut seen, "10 delete site", fs::remove_dir(site));
    }
    (seen, most)
}

#[test]
fn probe() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("probe");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let site = root.join("site");
    let mut all = Seen::new();
    let mut most = 0;
    std::thread::scope(|scope| {
        let site = &site;
        let threads: Vec<_> = (0..2)
            .map(|who| scope.spawn(move || work(site, who)))
            .collect();
        for one in threads {
            let (seen, row) = one.join().unwrap();
            most = most.max(row);
            for (what, count) in seen {
                *all.entry(what).or_default() += count;
            }
        }
    });
    for ((what, said), count) in all {
        println!("PROBE {what}: {said}: {count}");
    }
    println!("PROBE most EINVAL in a row: {most}");
}
