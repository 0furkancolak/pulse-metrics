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
    assert!(dashboard.top_processes(6).is_empty());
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
    let visible = |dashboard: &Dashboard| dashboard.history.within(dashboard.visible()).count();
    assert_eq!(visible(&dashboard), 61);
    dashboard.range = TimeRange::FiveMinutes;
    assert_eq!(visible(&dashboard), 301);
    dashboard.range = TimeRange::FifteenMinutes;
    assert_eq!(visible(&dashboard), 401);
}

#[test]
fn pointing_at_a_chart_describes_that_moment() {
    let mut dashboard = dashboard(400);
    assert!(dashboard.move_cursor(Some(0.5)));
    assert!(!dashboard.move_cursor(Some(0.5)));
    assert_eq!(dashboard.described_moment(), "30 s ago");
    dashboard.range = TimeRange::FiveMinutes;
    assert_eq!(dashboard.described_moment(), "2 min 30 s ago");
    dashboard.move_cursor(None);
    assert_eq!(dashboard.described_moment(), "now");
}

#[test]
fn pointing_before_the_first_sample_describes_the_present() {
    let mut dashboard = dashboard(10);
    dashboard.move_cursor(Some(0.1));
    assert!(dashboard.pointed_sample().is_none());
    assert_eq!(dashboard.described_moment(), "now");
}

#[test]
fn processes_follow_the_chosen_order() {
    let mut dashboard = dashboard(0);
    assert_eq!(dashboard.top_processes(6)[0].name, "busy");
    dashboard.process_order = ProcessOrder::Memory;
    assert_eq!(dashboard.top_processes(6)[0].name, "large");
    assert_eq!(dashboard.process(30).unwrap().name, "large");
}

#[test]
fn holding_keeps_the_view_still_while_time_goes_on() {
    let mut dashboard = dashboard(400);
    dashboard.toggle_hold();
    let held = dashboard.visible();
    let mut later = sample_snapshot();
    later.collection.finished_at_unix_seconds += 430.0;
    dashboard.record(later);
    assert_eq!(dashboard.visible(), held);
    assert_eq!(dashboard.described_moment(), "30 s ago");
    dashboard.follow();
    assert_eq!(dashboard.described_moment(), "now");
}

#[test]
fn stepping_back_stops_at_the_oldest_sample_and_forth_at_the_present() {
    let mut dashboard = dashboard(400);
    dashboard.pan(Step::Back);
    assert_eq!(dashboard.described_moment(), "15 s ago");
    for _ in 0..100 {
        dashboard.pan(Step::Back);
    }
    assert_eq!(dashboard.visible().start, dashboard.history.oldest().unwrap().unix_seconds);
    for _ in 0..100 {
        dashboard.pan(Step::Forward);
    }
    assert!(!dashboard.is_held());
}

#[test]
fn a_short_history_cannot_be_panned() {
    let mut dashboard = dashboard(10);
    dashboard.pan(Step::Back);
    assert!(!dashboard.is_held());
    dashboard.toggle_hold();
    dashboard.pan(Step::Back);
    assert!(dashboard.is_held(), "panning must not end a pause");
}

#[test]
fn looking_at_a_position_centers_it() {
    let mut dashboard = dashboard(3600);
    dashboard.look_at(0.5);
    let visible = dashboard.visible();
    assert_eq!((visible.start + visible.end) / 2.0, dashboard.remembered().start + 1800.0);
    dashboard.look_at(1.0);
    assert!(!dashboard.is_held());
}

#[test]
fn the_cursor_also_shows_the_processes_of_its_moment() {
    let mut dashboard = dashboard(30);
    let mut later = sample_snapshot();
    later.collection.finished_at_unix_seconds += 31.0;
    later.processes.as_mut().unwrap()[0].cpu_ratio = 9.0;
    dashboard.record(later);
    assert_eq!(dashboard.top_processes(6)[0].name, "small");
    dashboard.step_cursor(Step::Back);
    assert_eq!(dashboard.top_processes(6)[0].name, "busy");
    assert_eq!(dashboard.time_labels(), ["1 min ago", "30 s ago", "now"]);
}

#[test]
fn traffic_can_be_narrowed_down_to_one_device() {
    let mut dashboard = dashboard(1);
    let read = |dashboard: &Dashboard| {
        dashboard.flow(Traffic::Disk, dashboard.described_sample().unwrap()).map(|flow| flow.incoming)
    };
    assert_eq!(dashboard.devices(Traffic::Disk), ["/dev/sda1"]);
    dashboard.choose_device(Traffic::Disk, Some("/dev/sda1".into()));
    assert_eq!(read(&dashboard), Some(1000.0));
    dashboard.choose_device(Traffic::Disk, Some("/dev/gone".into()));
    assert_eq!(read(&dashboard), None);
    dashboard.choose_device(Traffic::Disk, None);
    dashboard.choose_next_device(Traffic::Disk);
    assert_eq!(dashboard.chosen_device(Traffic::Disk), Some("/dev/sda1"));
    dashboard.choose_next_device(Traffic::Disk);
    assert_eq!(dashboard.chosen_device(Traffic::Disk), None);
}

#[test]
fn core_heat_leaves_unmeasured_time_empty() {
    let dashboard = dashboard(29);
    let heat = dashboard.core_heat(6);
    assert_eq!(heat[1], [None, None, None, Some(0.5), Some(0.5), Some(0.5)]);
    assert!(dashboard.core_heat(0).iter().all(Vec::is_empty));
}

#[test]
fn statistics_cover_the_visible_time() {
    let dashboard = dashboard(10);
    let statistics = dashboard.statistics(|sample| Some(sample.cpu_ratio)).unwrap();
    assert_eq!(statistics, Statistics { lowest: 0.375, average: 0.375, highest: 0.375 });
    assert_eq!(dashboard.statistics(|sample| sample.battery_ratio.filter(|_| false)), None);
}

#[test]
fn exceeded_limits_are_reported_once() {
    let mut dashboard = Dashboard::new();
    dashboard.set_thresholds(Thresholds { memory_ratio: Some(0.7), ..Thresholds::default() });
    assert_eq!(dashboard.record(sample_snapshot()).len(), 1);
    let mut later = sample_snapshot();
    later.collection.finished_at_unix_seconds += 1.0;
    assert!(dashboard.record(later).is_empty());
    assert_eq!(dashboard.alerts.len(), 1);
}

#[test]
fn disks_show_the_space_they_had_at_that_moment() {
    let mut dashboard = dashboard(1);
    let before = dashboard.described_filesystems()[0].available_bytes;
    let mut later = sample_snapshot();
    later.collection.finished_at_unix_seconds += 2.0;
    later.filesystems[0].available_bytes = 5;
    dashboard.record(later);
    assert_eq!(dashboard.described_filesystems()[0].available_bytes, 5);
    assert!(dashboard.describes_present());
    dashboard.step_cursor(Step::Back);
    assert_eq!(dashboard.described_filesystems()[0].available_bytes, before);
    assert!(!dashboard.describes_present());
}
