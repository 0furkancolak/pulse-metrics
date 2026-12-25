use super::*;
use crate::snapshot::fixture::sample_snapshot;

#[test]
fn summary_shows_every_section() {
    let expected = "\
CPU      37.5% busy on 2 logical CPUs
Load     0.50 1.25 2.00 (1, 5, 15 minutes)
Uptime   1 d 2 h 3 min
Memory   4.0 GiB available of 16.0 GiB
Swap     1.0 GiB available of 2.0 GiB
Pressure warning (memory)
Battery  80%, discharging
Temperatures
  cpu  61.5 °C
Disks
  /mnt/my \"disk\"\u{fffd}  400 B available of 1000 B (ext4)
Disk activity (totals since the machine started)
  /dev/sda1  read 3.0 MiB, written 5.0 MiB
Network (totals since the interface came up)
  eth0  received 2.0 KiB, transmitted 4.0 KiB, errors 9
Agent    0.25 s CPU time, 5.0 MiB resident memory
";
    assert_eq!(render(&sample_snapshot(), None), expected);
}

#[test]
fn missing_parts_are_named_or_left_out() {
    let mut snapshot = sample_snapshot();
    snapshot.memory.swap_total_bytes = 0;
    snapshot.filesystems.clear();
    snapshot.agent = None;
    snapshot.battery = None;
    snapshot.memory.pressure = None;
    snapshot.temperatures.clear();
    let text = render(&snapshot, None);
    assert!(text.contains("Swap     none\n"));
    assert!(text.contains("Disks\n  none found\n"));
    for absent in ["Agent", "Battery", "Pressure", "Temperatures"] {
        assert!(!text.contains(absent), "{absent}");
    }
}

#[test]
fn top_processes_are_listed_in_order() {
    let snapshot = sample_snapshot();
    let top = TopProcesses::new(snapshot.processes.as_deref().unwrap(), 2);
    let expected = "\
Top processes by CPU
       20   150.0%     2.0 MiB  busy
       30    25.0%     1.0 GiB  large
Top processes by memory
       30    25.0%     1.0 GiB  large
       20   150.0%     2.0 MiB  busy
";
    let text = render(&snapshot, Some(&top));
    assert!(text.contains(expected), "{text}");
}
