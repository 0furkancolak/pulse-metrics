//! Notifications through the command line tools the operating systems bring along.

use std::env;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;

const TITLE: &str = "Pulse Metrics";
const TOOL: &str = if cfg!(target_os = "macos") {
    "osascript"
} else if cfg!(windows) {
    "powershell.exe"
} else {
    "notify-send"
};

/// Says in advance why notifications cannot work, while there is still a place to say it.
pub fn check_available() -> io::Result<()> {
    let is_installed = |folder: PathBuf| folder.join(TOOL).is_file();
    if env::split_paths(&env::var_os("PATH").unwrap_or_default()).any(is_installed) {
        return Ok(());
    }
    Err(io::Error::new(ErrorKind::NotFound, format!("notifications need the program {TOOL}")))
}

/// Returns at once. Failures are dropped, because this is called while a live view owns the
/// terminal and the alert itself is visible there anyway.
pub fn show(message: String) {
    let _ = thread::Builder::new().name("notification".into()).spawn(move || {
        let mut command = command(&message);
        let _ = command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    });
}

/// The message is an argument of the script and never part of it, so it cannot run anything.
#[cfg(target_os = "macos")]
fn command(message: &str) -> Command {
    let mut command = Command::new(TOOL);
    let show = format!("display notification (item 1 of argv) with title \"{TITLE}\"");
    command.args(["-e", "on run argv", "-e", &show, "-e", "end run", "--", message]);
    command
}

/// The script reads the message from its environment, so the message cannot run anything. Windows
/// shows notifications only for registered programs, and PowerShell is one of them.
#[cfg(windows)]
fn command(message: &str) -> Command {
    use std::os::windows::process::CommandExt;

    /// Without this a console window would flash.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const SCRIPT: &str = include_str!("notification/toast.ps1");

    let mut command = Command::new(TOOL);
    command.args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT]);
    command.env("PULSE_METRICS_TITLE", TITLE).env("PULSE_METRICS_MESSAGE", message);
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

#[cfg(all(unix, not(target_os = "macos")))]
fn command(message: &str) -> Command {
    let mut command = Command::new(TOOL);
    command.args(["--app-name", TITLE, "--", TITLE, message]);
    command
}
