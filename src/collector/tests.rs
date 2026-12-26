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
    let mut collector = Collector::new(ProcessScope::OwnOnly).unwrap();
    thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
    let snapshot = collector.collect();

    assert!(!snapshot.cpu.core_ratios.is_empty());
    assert!(snapshot.cpu.core_ratios.iter().all(|ratio| (0.0..=1.0).contains(ratio)));
    assert!(snapshot.memory.total_bytes > 0);
    assert!(snapshot.memory.available_bytes <= snapshot.memory.total_bytes);
    assert!(!snapshot.networks.is_empty());
    // Windows has no load average.
    assert_eq!(snapshot.load.is_some(), !cfg!(windows));
    assert!(snapshot.uptime_seconds.unwrap() > 0);
    assert_eq!(snapshot.processes, None);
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

#[test]
fn all_processes_include_this_busy_one() {
    let mut collector = Collector::new(ProcessScope::All).unwrap();
    let started = Instant::now();
    while started.elapsed() < sysinfo::MINIMUM_CPU_UPDATE_INTERVAL * 2 {
        std::hint::spin_loop();
    }
    let processes = collector.collect().processes.unwrap();
    let own = processes.iter().find(|process| process.pid == std::process::id()).unwrap();
    assert!(own.cpu_ratio > 0.1);
    assert!(own.resident_bytes > 0);
    assert!(!own.name.is_empty());
}

/// On macOS the start of other users' processes is not readable.
#[test]
fn no_process_runs_longer_than_the_computer() {
    let snapshot = Collector::new(ProcessScope::All).unwrap().collect();
    let uptime = snapshot.uptime_seconds.unwrap();
    let processes = snapshot.processes.unwrap();
    let longest = processes.iter().filter_map(|process| process.running_seconds).max().unwrap();
    // The start times are rounded and the clock may have been corrected since.
    assert!(longest <= uptime + 60, "{longest} is more than {uptime}");
}

#[test]
fn process_usage_is_cpu_time_per_elapsed_time() {
    assert_eq!(processes::cpu_ratio(500, 2.0), 0.25);
    assert_eq!(processes::cpu_ratio(4000, 2.0), 2.0);
    assert_eq!(processes::cpu_ratio(500, 0.0), 0.0);
}

#[test]
fn occasional_values_are_only_read_again_when_old() {
    static READS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    fn source() -> u32 {
        READS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }
    let mut lasting = Occasional::new(source, Duration::from_secs(3600));
    assert_eq!([lasting.read(), lasting.read()], [0, 0]);
    let mut outdated = Occasional::new(source, Duration::ZERO);
    assert_eq!([outdated.read(), outdated.read()], [1, 2]);
}
