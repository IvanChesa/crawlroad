//! Open the browser of the system.

use std::process::{Command, Stdio};

use anyhow::{Context, Result};

/// `address` is one of ours: it has nothing that a shell could take for an
/// order, and it does not go through any.
pub fn open(address: &str) -> Result<()> {
    let mut command = if cfg!(windows) {
        let system = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        let program = std::path::Path::new(&system).join("System32\\rundll32.exe");
        let mut command = Command::new(program);
        command.arg("url.dll,FileProtocolHandler");
        command
    } else if cfg!(target_os = "macos") {
        Command::new("/usr/bin/open")
    } else {
        Command::new("xdg-open")
    };
    let quiet = command
        .arg(address)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut opening = quiet.spawn().context("could not open the browser")?;
    // Some systems keep what has ended until somebody asks for it.
    std::thread::spawn(move || opening.wait());
    Ok(())
}
