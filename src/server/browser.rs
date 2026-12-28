//! Ask the system to open something: the application in the browser, and the
//! folder of the crawls.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};

/// `address` is one of ours: it has nothing that a shell could take for an
/// order, and it does not go through any.
pub fn open(address: &str) -> Result<()> {
    let mut command = if cfg!(windows) {
        let mut command = Command::new(of_windows("System32\\rundll32.exe"));
        command.arg("url.dll,FileProtocolHandler");
        command
    } else if cfg!(target_os = "macos") {
        Command::new("/usr/bin/open")
    } else {
        Command::new("xdg-open")
    };
    command.arg(address);
    start(command).context("could not open the browser")
}

/// `folder` is the one that the person chose when the program was started. It
/// goes to the program that shows folders, and not to whatever would open that
/// name: on a Mac a folder can be a program.
pub fn open_folder(folder: &Path) -> Result<()> {
    ensure!(folder.is_dir(), "{} is not a folder", folder.display());
    // So that it cannot be taken for an option.
    let folder = std::path::absolute(folder)?;
    let mut command = if cfg!(windows) {
        Command::new(of_windows("explorer.exe"))
    } else if cfg!(target_os = "macos") {
        let mut command = Command::new("/usr/bin/open");
        command.args(["-a", "Finder"]);
        command
    } else {
        Command::new("xdg-open")
    };
    name(&mut command, &folder);
    start(command).context("could not open the folder")
}

/// Explorer reads a comma as the end of the folder, unless it is in quotes. A
/// path of Windows has none inside.
#[cfg(windows)]
fn name(command: &mut Command, folder: &Path) {
    use std::os::windows::process::CommandExt;
    let mut quoted = std::ffi::OsString::from("\"");
    quoted.push(folder);
    quoted.push("\"");
    command.raw_arg(quoted);
}

#[cfg(not(windows))]
fn name(command: &mut Command, folder: &Path) {
    command.arg(folder);
}

/// By its whole path, so that it is not another one with the same name.
fn of_windows(program: &str) -> PathBuf {
    let system = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    Path::new(&system).join(program)
}

fn start(mut command: Command) -> std::io::Result<()> {
    let quiet = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut opening = quiet.spawn()?;
    // Some systems keep what has ended until somebody asks for it.
    std::thread::spawn(move || opening.wait());
    Ok(())
}
