//! The live view in a terminal that goes away. `script` provides the terminal. It takes its
//! arguments in another order on Linux, so this runs on macOS only.
#![cfg(target_os = "macos")]

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(30);

/// A live view that does not end keeps a processor busy for ever.
struct KilledAfterFailure(String);

impl Drop for KilledAfterFailure {
    fn drop(&mut self) {
        if thread::panicking() {
            let _ = Command::new("kill").args(["-s", "KILL", &self.0]).status();
        }
    }
}

fn wait_until(what: &str, condition: impl Fn() -> bool) {
    let started = Instant::now();
    while !condition() {
        assert!(started.elapsed() < TIMEOUT, "waited too long until {what}");
        thread::sleep(Duration::from_millis(50));
    }
}

fn is_alive(pid: &str) -> bool {
    Command::new("kill").args(["-0", pid]).stderr(Stdio::null()).status().unwrap().success()
}

#[test]
fn a_closed_terminal_ends_the_live_view() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("closed-terminal");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let screen = folder.join("screen");
    // Ignoring the signal is what `nohup` does. Only the terminal itself tells about its end then.
    let watch = "stty rows 40 cols 120; trap '' HUP; echo $$ > pid; exec \"$0\" once --watch";
    let mut terminal = Command::new("script")
        .args(["-q", "-t", "0"])
        .arg(&screen)
        .args(["sh", "-c", watch, env!("CARGO_BIN_EXE_pulse-metrics")])
        .env("XDG_CONFIG_HOME", "/nonexistent")
        .env("TERM", "xterm-256color")
        .current_dir(&folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let read_pid = || fs::read_to_string(folder.join("pid")).unwrap_or_default().trim().to_owned();
    wait_until("the live view starts", || !read_pid().is_empty());
    let pid = read_pid();
    let _cleanup = KilledAfterFailure(pid.clone());
    wait_until("the live view is drawn", || fs::metadata(&screen).is_ok_and(|file| file.len() > 1000));

    terminal.kill().unwrap();
    terminal.wait().unwrap();
    wait_until("the live view ends", || !is_alive(&pid));
}
