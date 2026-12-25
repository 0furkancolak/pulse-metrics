use super::*;
use crate::snapshot::fixture::sample_snapshot;

/// A dashboard fed one snapshot per second, each reading 1000 more bytes from disk.
fn dashboard(seconds: u32) -> Dashboard {
    let mut dashboard = Dashboard::new();
    for second in 0..=seconds {
        let mut snapshot = sample_snapshot();
        snapshot.collection.finished_at_unix_seconds += f64::from(second);
        snapshot.drives[0].read_bytes += u64::from(second) * 1000;
        dashboard.record(snapshot);
    }
    dashboard
}

#[test]
fn an_empty_dashboard_has_nothing_to_show() {
    let dashboard = Dashboard::new();
    assert!(dashboard.described_sample().is_none());
    assert!(dashboard.top_processes().is_empty());
    assert_eq!(dashboard.described_moment(), "now");
}

#[test]
fn recording_derives_used_memory_and_rates() {
    let dashboard = dashboard(1);
    let sample = dashboard.described_sample().unwrap();
    assert_eq!(sample.memory_used_bytes, 12 << 30);
    assert_eq!(sample.load.unwrap().five_minutes, 1.25);
    assert_eq!(sample.rates.as_ref().unwrap().disk.incoming, 1000.0);
}

#[test]
fn the_range_decides_how_much_is_visible() {
    let mut dashboard = dashboard(400);
    let visible = |dashboard: &Dashboard| dashboard.history.since(dashboard.oldest_visible()).count();
    assert_eq!(visible(&dashboard), 61);
    dashboard.range = TimeRange::FiveMinutes;
    assert_eq!(visible(&dashboard), 301);
    dashboard.range = TimeRange::FifteenMinutes;
    assert_eq!(visible(&dashboard), 401);
}

#[test]
fn pointing_at_a_chart_describes_that_moment() {
    let mut dashboard = dashboard(400);
    assert!(dashboard.move_pointer(Some(0.5)));
    assert!(!dashboard.move_pointer(Some(0.5)));
    assert_eq!(dashboard.described_moment(), "30 s ago");
    dashboard.range = TimeRange::FiveMinutes;
    assert_eq!(dashboard.described_moment(), "2 min 30 s ago");
    dashboard.move_pointer(None);
    assert_eq!(dashboard.described_moment(), "now");
}

#[test]
fn pointing_before_the_first_sample_describes_the_present() {
    let mut dashboard = dashboard(10);
    dashboard.move_pointer(Some(0.1));
    assert!(dashboard.pointed_sample().is_none());
    assert_eq!(dashboard.described_moment(), "now");
}

#[test]
fn processes_follow_the_chosen_order() {
    let mut dashboard = dashboard(0);
    assert_eq!(dashboard.top_processes()[0].name, "busy");
    dashboard.process_order = ProcessOrder::Memory;
    assert_eq!(dashboard.top_processes()[0].name, "large");
    assert_eq!(dashboard.process(30).unwrap().name, "large");
}
