//! Files that are whole or are not there.
//!
//! Each one is written under another name, next to its place, and only takes it
//! when nothing is missing. If the program is stopped or the disk fills up, what
//! was there before stays as it was. A program that is killed can leave behind a
//! file that ends in `.part`: the next one that writes there replaces it.

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

/// Files that go together: none takes its place until all of them are written.
#[derive(Default)]
pub struct Batch {
    /// Where each one is, and its place.
    ready: Vec<(PathBuf, PathBuf)>,
}

impl Batch {
    /// Write the file that goes at `path`.
    pub fn write(
        &mut self,
        path: &Path,
        contents: impl FnOnce(&mut BufWriter<File>) -> Result<()>,
    ) -> Result<()> {
        // If it is a link, what has to be replaced is what it leads to.
        let place = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        // Something like `/dev/stdout` has nothing to lose, and cannot be
        // replaced.
        let special = fs::metadata(&place).is_ok_and(|found| !found.is_file() && !found.is_dir());
        let part = if special {
            place.clone()
        } else {
            let mut part = place.clone().into_os_string();
            part.push(".part");
            self.ready.push((part.clone().into(), place));
            part.into()
        };
        let write = || -> Result<()> {
            let mut out = BufWriter::new(File::create(&part)?);
            contents(&mut out)?;
            out.flush()?;
            // Some disks only say here that they are full.
            if !special {
                out.get_ref().sync_all()?;
            }
            Ok(())
        };
        write().with_context(|| format!("could not write {}", path.display()))
    }

    /// Put every file in its place. If one cannot be replaced, the others are.
    pub fn finish(mut self) -> Result<()> {
        let mut failed = Vec::new();
        for (part, place) in std::mem::take(&mut self.ready) {
            if let Err(error) = fs::rename(&part, &place) {
                let _ = fs::remove_file(&part);
                let name = place.file_name().unwrap_or_default().to_string_lossy();
                failed.push(format!("{name} ({error})"));
            }
        }
        if !failed.is_empty() {
            bail!(
                "could not replace {}. Is it open in another program?",
                failed.join(", ")
            );
        }
        Ok(())
    }
}

impl Drop for Batch {
    fn drop(&mut self) {
        for (part, _) in &self.ready {
            let _ = fs::remove_file(part);
        }
    }
}

/// Write one file.
pub fn write(path: &Path, text: &str) -> Result<()> {
    let mut batch = Batch::default();
    batch.write(path, |out| Ok(out.write_all(text.as_bytes())?))?;
    batch.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("crawlroad-whole-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn names(dir: &Path) -> Vec<String> {
        let files = fs::read_dir(dir).unwrap();
        let names = files.map(|file| file.unwrap().file_name().into_string().unwrap());
        let mut names: Vec<String> = names.collect();
        names.sort();
        names
    }

    #[test]
    fn nothing_is_replaced_until_everything_is_written() {
        let dir = folder("batch");
        let (a, b) = (dir.join("a.txt"), dir.join("b.txt"));
        write(&a, "old a").unwrap();
        write(&b, "old b").unwrap();

        let mut batch = Batch::default();
        batch.write(&a, |out| Ok(out.write_all(b"new a")?)).unwrap();
        assert_eq!(fs::read_to_string(&a).unwrap(), "old a");
        // The disk fills up half-way through the second one.
        let error = batch.write(&b, |out| {
            out.write_all(b"new")?;
            bail!("no space left")
        });
        let error = format!("{:#}", error.unwrap_err());
        assert!(
            error.contains("b.txt") && error.ends_with("no space left"),
            "{error}"
        );
        drop(batch);
        assert_eq!(fs::read_to_string(&a).unwrap(), "old a");
        assert_eq!(fs::read_to_string(&b).unwrap(), "old b");
        assert_eq!(names(&dir), ["a.txt", "b.txt"]);

        let mut batch = Batch::default();
        batch.write(&a, |out| Ok(out.write_all(b"new a")?)).unwrap();
        batch.write(&b, |out| Ok(out.write_all(b"new b")?)).unwrap();
        batch.finish().unwrap();
        assert_eq!(fs::read_to_string(&a).unwrap(), "new a");
        assert_eq!(fs::read_to_string(&b).unwrap(), "new b");
        assert_eq!(names(&dir), ["a.txt", "b.txt"]);
        fs::remove_dir_all(&dir).unwrap();
    }

    /// The case of a table open in a program that does not let go of it.
    #[test]
    fn what_cannot_be_replaced_does_not_stop_the_others() {
        let dir = folder("busy");
        let (a, b) = (dir.join("a.txt"), dir.join("b.txt"));
        // No file can take the place of a folder.
        fs::create_dir_all(a.join("inside")).unwrap();
        let mut batch = Batch::default();
        batch.write(&a, |out| Ok(out.write_all(b"new a")?)).unwrap();
        batch.write(&b, |out| Ok(out.write_all(b"new b")?)).unwrap();
        let error = batch.finish().unwrap_err().to_string();
        assert!(
            error.contains("a.txt") && !error.contains("b.txt"),
            "{error}"
        );
        assert_eq!(names(&dir), ["a.txt", "b.txt"]);
        assert_eq!(fs::read_to_string(&b).unwrap(), "new b");
        fs::remove_dir_all(&dir).unwrap();
    }
}
