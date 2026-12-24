use super::*;
use crate::snapshot::fixture::sample_snapshot;

#[test]
fn summary_shows_every_section() {
    let expected = "\
CPU      37.5% busy on 2 logical CPUs
Memory   4.0 GiB available of 16.0 GiB
Swap     1.0 GiB available of 2.0 GiB
Disks
  /mnt/my \"disk\"\u{fffd}  400 B available of 1000 B (ext4)
Network (totals since the interface came up)
  eth0  received 2.0 KiB, transmitted 4.0 KiB, errors 9
Agent    0.25 s CPU time, 5.0 MiB resident memory
";
    assert_eq!(render(&sample_snapshot()), expected);
}

#[test]
fn missing_parts_are_named_or_left_out() {
    let mut snapshot = sample_snapshot();
    snapshot.memory.swap_total_bytes = 0;
    snapshot.filesystems.clear();
    snapshot.agent = None;
    let text = render(&snapshot);
    assert!(text.contains("Swap     none\n"));
    assert!(text.contains("Disks\n  none found\n"));
    assert!(!text.contains("Agent"));
}

#[test]
fn bytes_use_binary_units() {
    assert_eq!(format_bytes(0), "0 B");
    assert_eq!(format_bytes(1023), "1023 B");
    assert_eq!(format_bytes(1536), "1.5 KiB");
    assert_eq!(format_bytes(u64::MAX), "16384.0 PiB");
}

#[test]
fn terminal_escape_sequences_are_neutralised() {
    assert_eq!(printable("disk\u{1b}[2J"), "disk\u{fffd}[2J");
}
