use super::*;
use crate::units::format_percent;

#[test]
fn rate_axes_have_round_labels_above_the_peak() {
    let axis = rate_axis(3.0 * 1024.0 * 1024.0);
    assert_eq!(axis.limit, 4.0 * 1024.0 * 1024.0);
    assert_eq!(axis.labels, ["4 MiB/s", "2 MiB/s", "0"]);
    assert_eq!(rate_axis(1024.0 * 1024.0).labels, ["1 MiB/s", "512 KiB/s", "0"]);
}

#[test]
fn an_idle_rate_axis_is_not_empty() {
    assert_eq!(rate_axis(0.0).labels, ["1 KiB/s", "512 B/s", "0"]);
}

#[test]
fn extreme_rates_do_not_overflow() {
    assert!(rate_axis(f64::INFINITY).limit > 0.0);
    assert_eq!(rate_axis(f64::NAN), rate_axis(0.0));
}

#[test]
fn memory_axis_ends_at_the_installed_memory() {
    assert_eq!(memory_axis(16 << 30).labels, ["16.0 GiB", "8.0 GiB", "0"]);
    assert_eq!(memory_axis(0).limit, 1.0);
}

#[test]
fn load_axes_end_at_a_power_of_two() {
    assert_eq!(load_axis(0.0).labels, ["1", "0.5", "0"]);
    assert_eq!(load_axis(2.3).labels, ["4", "2", "0"]);
    assert!(load_axis(f64::INFINITY).limit.is_finite());
}

#[test]
fn an_unknown_value_is_not_a_zero() {
    assert_eq!(format_known(Some(0.0), format_percent), "0.0%");
    assert_eq!(format_known(None, format_percent), "-");
}
