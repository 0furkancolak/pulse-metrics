//! macOS and Windows always have a display to open the window on, so there is no failure to provoke.
#![cfg(any(not(feature = "gui"), target_os = "linux"))]

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::{Path, PathBuf};
use std::process::Command;

const PROGRAM: &str = env!("CARGO_BIN_EXE_pulse-metrics");

#[cfg(not(feature = "gui"))]
const WHY_NO_WINDOW: &str = "--features gui";
#[cfg(feature = "gui")]
const WHY_NO_WINDOW: &str = "DISPLAY";

/// Runs a command where no window can be opened and returns what it complained about.
fn failure_message(command: &mut Command) -> String {
    let output = command
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output()
        .unwrap();
    let message = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "{message}");
    message
}

/// The folders of a macOS app with the program inside. A link instead of a copy, because Linux
/// refuses to start a file that is still open for writing in another test.
#[cfg(unix)]
fn app_bundle(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name).join("Pulse.app/Contents/MacOS");
    fs::create_dir_all(&folder).unwrap();
    let program = folder.join("pulse-metrics");
    let _ = fs::remove_file(&program);
    fs::hard_link(PROGRAM, &program).unwrap();
    program
}

#[test]
fn the_reason_for_a_missing_window_is_reported() {
    for argument in ["gui", "--gui"] {
        assert!(failure_message(Command::new(PROGRAM).arg(argument)).contains(WHY_NO_WINDOW));
    }
}

/// A display server that is named but not there once ended the program with a panic.
#[test]
#[cfg(all(feature = "gui", target_os = "linux"))]
fn an_unreachable_display_is_an_error() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let output = Command::new(PROGRAM)
        .arg("gui")
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env("WAYLAND_DISPLAY", folder.join("no-such-socket"))
        .env("XDG_RUNTIME_DIR", folder)
        .output()
        .unwrap();
    let message = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "{message}");
    assert!(message.contains("cannot open a window"), "{message}");
}

#[cfg(unix)]
#[test]
fn a_double_click_on_the_app_opens_the_window() {
    let program = app_bundle("double-click");
    let message = failure_message(
        Command::new(program)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", "/nonexistent")
            .current_dir("/"),
    );
    assert!(message.contains(WHY_NO_WINDOW), "{message}");
}

#[cfg(unix)]
#[test]
fn the_program_inside_the_app_still_takes_commands() {
    let output = Command::new(app_bundle("commands")).arg("--version").output().unwrap();
    assert!(output.status.success());
    assert!(output.stdout.starts_with(b"pulse-metrics "));
}
