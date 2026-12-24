use std::process::{Command, Output, Stdio};

use serde_json::Value;

fn agent() -> Command {
    Command::new(env!("CARGO_BIN_EXE_pulse-metrics"))
}

fn run(args: &[&str]) -> Output {
    agent().args(args).output().unwrap()
}

#[test]
fn once_prints_a_summary_and_exits() {
    let output = run(&["once"]);
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    for heading in ["CPU ", "Load ", "Uptime ", "Memory ", "Swap ", "Disks", "Network ", "Agent "] {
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

/// Command lines can contain passwords.
#[test]
fn process_arguments_are_never_shown() {
    let secret = "3141.5926535";
    let mut child = Command::new("sleep").arg(secret).spawn().unwrap();
    let outputs = [run(&["once", "--top", "100"]), run(&["once", "--top", "100", "--json"])];
    child.kill().unwrap();
    child.wait().unwrap();
    for output in outputs {
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains("sleep"), "{text}");
        assert!(!text.contains(secret));
    }
}
