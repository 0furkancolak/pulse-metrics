use std::thread;

use super::*;

fn filesystem(device: &str, mountpoint: &str, size_bytes: u64) -> Filesystem {
    Filesystem {
        device: device.into(),
        mountpoint: mountpoint.into(),
        fstype: "ext4".into(),
        size_bytes,
        available_bytes: 0,
    }
}

#[test]
fn collects_real_values() {
    let mut collector = Collector::new().unwrap();
    thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
    let snapshot = collector.collect();

    assert!(!snapshot.cpu.core_ratios.is_empty());
    assert!(snapshot.cpu.core_ratios.iter().all(|ratio| (0.0..=1.0).contains(ratio)));
    assert!(snapshot.memory.total_bytes > 0);
    assert!(snapshot.memory.available_bytes <= snapshot.memory.total_bytes);
    assert!(!snapshot.networks.is_empty());
    assert!(snapshot.agent.unwrap().resident_bytes > 0);
    assert_eq!(snapshot.collection.completed, 1);
    assert_eq!(collector.collect().collection.completed, 2);
}

#[test]
fn later_mount_hides_the_earlier_one() {
    let mounts = [filesystem("/dev/a", "/data", 1), filesystem("/dev/b", "/data", 2)];
    assert_eq!(unique_by_mountpoint(mounts.into_iter()), [filesystem("/dev/b", "/data", 2)]);
}

#[test]
fn filesystems_without_storage_are_dropped_and_the_rest_sorted() {
    let mounts = [filesystem("b", "/b", 1), filesystem("none", "/virtual", 0), filesystem("a", "/a", 1)];
    let kept = unique_by_mountpoint(mounts.into_iter());
    assert_eq!(kept, [filesystem("a", "/a", 1), filesystem("b", "/b", 1)]);
}

#[test]
fn percentages_become_ratios() {
    assert_eq!(percent_to_ratio(25.0), 0.25);
    assert_eq!(percent_to_ratio(100.4), 1.0);
}

#[test]
fn a_problem_is_reported_once_each_time_it_starts() {
    let mut problem = OngoingProblem::default();
    let reports = [false, true, true, false, true].map(|present| problem.has_just_started(present));
    assert_eq!(reports, [false, true, false, false, true]);
}
