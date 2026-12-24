//! macOS always has a display to open the window on, so there is no failure to provoke.
#![cfg(any(not(feature = "gui"), target_os = "linux"))]

use std::process::Command;

/// Runs `gui` where no window can be opened and returns what it complained about.
fn failure_message() -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_pulse-metrics"))
        .arg("gui")
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    String::from_utf8(output.stderr).unwrap()
}

#[cfg(not(feature = "gui"))]
#[test]
fn a_build_without_the_window_says_how_to_get_it() {
    assert!(failure_message().contains("--features gui"));
}

#[cfg(feature = "gui")]
#[test]
fn a_missing_display_is_reported() {
    assert!(failure_message().contains("DISPLAY"));
}
