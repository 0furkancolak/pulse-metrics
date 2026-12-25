use super::*;
use crate::snapshot::fixture::sample_snapshot;

fn parse(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn output_is_valid_json_with_exact_values() {
    let parsed = parse(&render(&sample_snapshot(), None));
    assert_eq!(parsed["uptime_seconds"], 93_784);
    assert_eq!(parsed["load_average"]["five_minutes"], 1.25);
    assert_eq!(parsed["cpu"]["core_usage_ratios"], serde_json::json!([0.25, 0.5]));
    assert_eq!(parsed["memory"]["total_bytes"], 16_u64 << 30);
    assert_eq!(parsed["filesystems"][0]["mountpoint"], "/mnt/my \"disk\"\n");
    assert_eq!(parsed["disk_activity"][0]["written_bytes_total"], 5 << 20);
    assert_eq!(parsed["networks"][0]["transmitted"]["packets_total"], 5);
    assert_eq!(parsed["memory"]["pressure"], "warning");
    assert_eq!(parsed["temperatures"][0], serde_json::json!({"sensor": "cpu", "celsius": 61.5}));
    assert_eq!(parsed["battery"], serde_json::json!({"charge_ratio": 0.8, "state": "discharging"}));
    assert_eq!(parsed.get("top_processes"), None);
}

#[test]
fn top_processes_are_added_when_asked_for() {
    let snapshot = sample_snapshot();
    let top = TopProcesses::new(snapshot.processes.as_deref().unwrap(), 1);
    let parsed = parse(&render(&snapshot, Some(&top)));
    assert_eq!(parsed["top_processes"]["by_cpu"][0]["name"], "busy");
    assert_eq!(parsed["top_processes"]["by_memory"][0]["pid"], 30);
}

#[test]
fn unknown_values_are_null() {
    let snapshot = Snapshot { load: None, uptime_seconds: None, battery: None, ..sample_snapshot() };
    let parsed = parse(&render(&snapshot, None));
    assert!(parsed["load_average"].is_null());
    assert!(parsed["uptime_seconds"].is_null());
    assert!(parsed["battery"].is_null());
}

#[test]
fn awkward_text_and_numbers_survive() {
    let text = "quote \" slash \\ tab \t escape \u{1b} ü";
    assert_eq!(parse(&Value::from(text).to_string()), text);
    assert!(parse(&Value::from(f64::NAN).to_string()).is_null());
}
