use super::*;
use crate::snapshot::fixture::sample_snapshot;

#[track_caller]
fn assert_line(text: &str, line: &str) {
    assert!(text.lines().any(|candidate| candidate == line), "missing {line:?} in:\n{text}");
}

#[test]
fn every_measurement_has_its_unit_type_and_value() {
    let text = render(&sample_snapshot());
    for line in [
        "# TYPE host_load1 gauge",
        "host_load1 0.5",
        "host_load5 1.25",
        "host_load15 2",
        "# TYPE host_uptime_seconds gauge",
        "host_uptime_seconds 93784",
        "# TYPE host_disk_read_bytes_total counter",
        r#"host_disk_read_bytes_total{device="/dev/sda1"} 3145728"#,
        r#"host_disk_written_bytes_total{device="/dev/sda1"} 5242880"#,
        "# TYPE host_cpu_usage_ratio gauge",
        r#"host_cpu_usage_ratio{cpu="1"} 0.5"#,
        "# TYPE host_memory_available_bytes gauge",
        "host_memory_available_bytes 4294967296",
        "host_swap_free_bytes 1073741824",
        "# TYPE host_network_receive_bytes_total counter",
        r#"host_network_receive_bytes_total{interface="eth0"} 2048"#,
        r#"host_network_transmit_bytes_total{interface="eth0"} 4096"#,
        r#"host_network_receive_packets_total{interface="eth0"} 2"#,
        r#"host_network_transmit_packets_total{interface="eth0"} 5"#,
        r#"host_network_receive_errors_total{interface="eth0"} 3"#,
        r#"host_network_transmit_errors_total{interface="eth0"} 6"#,
        "# TYPE host_temperature_celsius gauge",
        r#"host_temperature_celsius{sensor="cpu"} 61.5"#,
        "# TYPE host_battery_charge_ratio gauge",
        "host_battery_charge_ratio 0.8",
        "# TYPE process_cpu_seconds_total counter",
        "process_cpu_seconds_total 0.25",
        "process_resident_memory_bytes 5242880",
        "pulse_metrics_collections_total 7",
        "pulse_metrics_collection_duration_seconds 0.0000005",
        "pulse_metrics_last_collection_timestamp_seconds 1700000000.5",
    ] {
        assert_line(&text, line);
    }
}

#[test]
fn awkward_mountpoints_stay_on_one_escaped_line() {
    let text = render(&sample_snapshot());
    let labels = r#"{device="/dev/sda1",fstype="ext4",mountpoint="/mnt/my \"disk\"\n"}"#;
    assert_line(&text, &format!("host_filesystem_size_bytes{labels} 1000"));
    assert_line(&text, &format!("host_filesystem_available_bytes{labels} 400"));
}

#[test]
fn unknown_values_are_omitted_instead_of_reported_as_zero() {
    let snapshot = Snapshot { agent: None, load: None, uptime_seconds: None, ..sample_snapshot() };
    let text = render(&snapshot);
    for name in ["process_", "host_load", "host_uptime"] {
        assert!(!text.contains(name), "{name} should be missing");
    }
}

#[test]
fn process_names_are_never_exposed() {
    assert!(!render(&sample_snapshot()).contains("large"));
}
