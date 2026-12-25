use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::alerts::Thresholds;
use crate::snapshot::fixture::sample_snapshot;

fn render(session: &Session, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| draw(frame, session)).unwrap();
    terminal.backend().to_string()
}

fn session_after_two_seconds() -> Session {
    let thresholds = Thresholds { memory_ratio: Some(0.7), ..Thresholds::default() };
    let mut session = Session::new(None, thresholds);
    assert_eq!(session.record(sample_snapshot()).len(), 1);
    let mut later = sample_snapshot();
    later.collection.finished_at_unix_seconds += 2.0;
    later.networks[0].received.bytes += 4096;
    assert!(session.record(later).is_empty(), "a lasting alert is not new");
    session
}

#[test]
fn every_section_is_visible() {
    let text = render(&session_after_two_seconds(), 100, 30);
    for expected in [
        "up 1 d 2 h 3 min",
        "battery 80% discharging",
        "! Memory is 75% used, the limit is 70%",
        "CPU 37.5% on 2 cores",
        "75.0%  Memory  4.0 GiB of 16.0 GiB free",
        "2.0 KiB/s in",
        "CPU▼",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in:\n{text}");
    }
}

#[test]
fn processes_follow_the_chosen_order() {
    let mut session = session_after_two_seconds();
    let position = |text: &str, name: &str| text.find(name).unwrap();
    let by_cpu = render(&session, 100, 30);
    assert!(position(&by_cpu, "busy") < position(&by_cpu, "large"));
    session.process_order = ProcessOrder::Memory;
    let by_memory = render(&session, 100, 30);
    assert!(position(&by_memory, "large") < position(&by_memory, "busy"));
}

#[test]
fn a_tiny_terminal_is_not_a_problem() {
    for (width, height) in [(1, 1), (10, 3), (40, 8)] {
        render(&session_after_two_seconds(), width, height);
    }
}
