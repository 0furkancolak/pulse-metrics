use std::process::{Command, Output, Stdio};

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
    for heading in ["CPU ", "Memory ", "Swap ", "Disks", "Network ", "Agent "] {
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
