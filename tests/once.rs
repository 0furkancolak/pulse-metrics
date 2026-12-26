use std::io::{BufRead, BufReader};
use std::process::{Command, Output, Stdio};

use serde_json::Value;

fn agent() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_pulse-metrics"));
    // Limits of whoever runs the tests would change the exit status.
    command.env("XDG_CONFIG_HOME", if cfg!(windows) { r"C:\nonexistent" } else { "/nonexistent" });
    command
}

fn run(args: &[&str]) -> Output {
    agent().args(args).output().unwrap()
}

#[test]
fn once_prints_a_summary_and_exits() {
    let output = run(&["once"]);
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    // Windows has no load average.
    assert_eq!(text.contains("\nLoad "), !cfg!(windows), "{text}");
    for heading in ["CPU ", "Uptime ", "Memory ", "Swap ", "Disks", "Network ", "Agent "] {
        assert!(text.lines().any(|line| line.starts_with(heading)), "missing {heading:?} in:\n{text}");
    }
}

#[test]
fn a_closed_output_pipe_is_not_an_error() {
    let mut child = agent().arg("once").stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
}

#[test]
fn bad_arguments_explain_themselves() {
    let output = run(&["serve", "--interval", "0"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(message.contains("--interval") && message.contains("Usage:"), "{message}");
}

#[test]
fn help_and_version_go_to_stdout() {
    assert!(run(&["--help"]).stdout.starts_with(b"Usage:"));
    assert!(run(&["--version"]).stdout.starts_with(b"pulse-metrics "));
}

#[test]
fn json_output_can_be_parsed() {
    let output = run(&["once", "--json", "--top", "3"]);
    assert!(output.status.success());
    let parsed: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(parsed["memory"]["total_bytes"].as_u64().unwrap() > 0);
    let by_memory = parsed["top_processes"]["by_memory"].as_array().unwrap();
    assert!((1..=3).contains(&by_memory.len()));
}

/// A program that keeps a core busy, and its name.
#[cfg(unix)]
fn busy_command(argument: &str) -> (Command, &'static str) {
    let mut command = Command::new("yes");
    command.arg(argument).stdout(Stdio::null());
    (command, "yes")
}

#[cfg(windows)]
fn busy_command(argument: &str) -> (Command, &'static str) {
    let mut command = Command::new("cmd");
    command.args(["/D", "/C", "for /L %i in (0,0,1) do @rem"]).arg(argument);
    (command, "cmd.exe")
}

/// Command lines can contain passwords.
#[test]
fn process_arguments_are_never_shown() {
    let secret = "3141.5926535";
    // Busy, because an idle process is not among the heaviest of a computer that runs hundreds.
    let (mut command, name) = busy_command(secret);
    let mut child = command.spawn().unwrap();
    let outputs = [run(&["once", "--top", "100"]), run(&["once", "--top", "100", "--json"])];
    child.kill().unwrap();
    child.wait().unwrap();
    for output in outputs {
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains(name), "{text}");
        assert!(!text.contains(secret));
    }
}

/// Runs with a settings file of its own instead of the one of whoever runs the tests.
fn run_with_settings(name: &str, settings: &str, args: &[&str]) -> Output {
    let folder = std::env::temp_dir().join(format!("pulse-metrics-once-{}-{name}", std::process::id()));
    std::fs::create_dir_all(folder.join("pulse-metrics")).unwrap();
    std::fs::write(folder.join("pulse-metrics/settings.conf"), settings).unwrap();
    let output = agent().args(args).env("XDG_CONFIG_HOME", &folder).output().unwrap();
    std::fs::remove_dir_all(folder).unwrap();
    output
}

#[test]
fn an_exceeded_limit_changes_the_exit_status() {
    // Some memory is always used, and never all of it.
    let exceeded = run_with_settings("low", "memory_percent = 1", &["once", "--json"]);
    assert_eq!(exceeded.status.code(), Some(3));
    assert!(serde_json::from_slice::<Value>(&exceeded.stdout).is_ok());
    assert!(String::from_utf8(exceeded.stderr).unwrap().starts_with("alert: Memory is "));

    let fine = run_with_settings("high", "memory_percent = 100", &["once"]);
    assert_eq!(fine.status.code(), Some(0));
}

#[test]
fn a_wrong_setting_is_reported() {
    let output = run_with_settings("wrong", "cpu = 5", &["once"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8(output.stderr).unwrap().contains("line 1: unknown setting \"cpu\""));
}

#[test]
fn watching_without_a_terminal_prints_one_object_per_line() {
    let mut child = agent()
        .args(["once", "--watch", "--interval", "1", "--json"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let lines = BufReader::new(child.stdout.take().unwrap()).lines().take(2);
    let times: Vec<f64> = lines
        .map(|line| serde_json::from_str::<Value>(&line.unwrap()).unwrap())
        .map(|object| object["collected_at_unix_seconds"].as_f64().unwrap())
        .collect();
    assert!(times[1] > times[0]);
    // The reader is gone, which ends the program by itself.
    assert!(child.wait().unwrap().success());
}
