use super::*;

#[test]
fn bytes_use_binary_units() {
    assert_eq!(format_bytes(0), "0 B");
    assert_eq!(format_bytes(1023), "1023 B");
    assert_eq!(format_bytes(1536), "1.5 KiB");
    assert_eq!(format_bytes(u64::MAX), "16384.0 PiB");
}

#[test]
fn durations_start_at_the_largest_unit_in_use() {
    assert_eq!(format_duration(59), "0 min");
    assert_eq!(format_duration(3_600), "1 h 0 min");
    assert_eq!(format_duration(93_784), "1 d 2 h 3 min");
}

#[test]
fn terminal_escape_sequences_are_neutralised() {
    assert_eq!(printable("disk\u{1b}[2J"), "disk\u{fffd}[2J");
}

#[test]
fn values_carry_their_unit() {
    assert_eq!(format_rate(1536.4), "1.5 KiB/s");
    assert_eq!(format_percent(0.1234), "12.3%");
}

#[test]
fn a_single_thing_is_not_plural() {
    assert_eq!(format_count(0, "core", "cores"), "0 cores");
    assert_eq!(format_count(1, "core", "cores"), "1 core");
    assert_eq!(format_count(2, "core", "cores"), "2 cores");
}
