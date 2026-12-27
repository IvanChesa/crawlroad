//! One program for each folder of crawls. The second one does not start: it
//! asks the first one for a ticket and opens another page of it.
//!
//! The first one holds a lock, that the system lets go whatever way it ends,
//! and leaves beside it its port and a key that is only good to ask for
//! tickets. Both are in a folder that only this user can read.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use super::secret::Secret;
use crate::{BRAND, NAME};

pub enum Turn {
    Ours(Held),
    /// Another one has the folder: a new address of it, with its ticket.
    Taken(String),
}

pub struct Held {
    /// Unlocked when it is closed.
    _lock: File,
    note: PathBuf,
}

#[derive(Serialize, Deserialize)]
struct Note {
    port: u16,
    /// See [`Held::tell`].
    helper: String,
}

/// The private folder of this user for what only matters while the program is
/// open.
pub fn default_state() -> Option<PathBuf> {
    let from = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let absolute = |path: &PathBuf| path.is_absolute();
    if cfg!(windows) {
        let local = from("LOCALAPPDATA").filter(absolute)?;
        return Some(local.join(BRAND));
    }
    if let Some(run) = from("XDG_RUNTIME_DIR").filter(absolute) {
        return Some(run.join(NAME));
    }
    let home = std::env::home_dir().filter(absolute)?;
    Some(home.join(if cfg!(target_os = "macos") {
        "Library/Application Support/Crawlroad"
    } else {
        ".cache/crawlroad"
    }))
}

/// Take the turn for `folder`, that exists.
pub async fn take(state: &Path, folder: &Path) -> Result<Turn> {
    let folder = fs::canonicalize(folder)
        .with_context(|| format!("could not use the folder {}", folder.display()))?;
    make_private(state).with_context(|| format!("could not create {}", state.display()))?;
    let name = crate::kept::fingerprint(&folder.to_string_lossy());
    let path = state.join(format!("{name:016x}.lock"));
    let note = state.join(format!("{name:016x}.json"));
    let lock = private(OpenOptions::new().write(true).create(true).truncate(false))
        .open(&path)
        .with_context(|| format!("could not write {}", path.display()))?;

    // The other one may be starting, and have not said its port yet, or may be
    // closing.
    for _ in 0..30 {
        match lock.try_lock() {
            Ok(()) => return Ok(Turn::Ours(Held { _lock: lock, note })),
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(error)) => {
                return Err(error).with_context(|| format!("could not lock {}", path.display()));
            }
        }
        if let Some(address) = ask(&note).await {
            return Ok(Turn::Taken(address));
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    bail!(
        "{BRAND} is already open with the folder {}, but it does not answer",
        folder.display()
    )
}

async fn ask(note: &Path) -> Option<String> {
    let note: Note = serde_json::from_slice(&fs::read(note).ok()?).ok()?;
    let origin = format!("http://127.0.0.1:{}", note.port);
    // Whatever proxy there is, this does not leave the computer.
    let client = reqwest::Client::builder().no_proxy();
    let client = client.timeout(Duration::from_secs(2)).build().ok()?;
    let request = client.post(format!("{origin}/api/ticket"));
    let answer = request.bearer_auth(note.helper).send().await.ok()?;
    let answer = answer.error_for_status().ok()?.bytes().await.ok()?;
    let answer: serde_json::Value = serde_json::from_slice(&answer).ok()?;
    Some(format!("{origin}/#{}", answer["ticket"].as_str()?))
}

impl Held {
    /// Say where this program is, and with which key others can ask it for a
    /// ticket.
    pub fn tell(&self, port: u16, helper: &Secret) -> Result<()> {
        let note = Note {
            port,
            helper: helper.told().to_string(),
        };
        let part = self.note.with_extension("part");
        let _ = fs::remove_file(&part);
        let write = || -> std::io::Result<()> {
            let mut file = private(OpenOptions::new().write(true).create_new(true)).open(&part)?;
            file.write_all(&serde_json::to_vec(&note)?)?;
            drop(file);
            fs::rename(&part, &self.note)
        };
        write().with_context(|| format!("could not write {}", self.note.display()))
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.note);
    }
}

fn private(options: &mut OpenOptions) -> &mut OpenOptions {
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(options, 0o600);
    options
}

fn make_private(dir: &Path) -> std::io::Result<()> {
    if let Some(parent) = dir.parent() {
        fs::create_dir_all(parent)?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        match fs::DirBuilder::new().mode(0o700).create(dir) {
            // It fails if it is of another user, which is what is wanted.
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
            }
            made => made,
        }
    }
    // The one of the user, in Windows, is already private.
    #[cfg(not(unix))]
    fs::create_dir_all(dir)
}
