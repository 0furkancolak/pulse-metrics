use std::fs;

use super::*;
use crate::snapshot::fixture::sample_snapshot;
use crate::test_directory::TestDirectory;

fn samples() -> Vec<Sample> {
    vec![Sample::new(&sample_snapshot(), None), Sample { unix_seconds: 7.0, ..Sample::default() }]
}

#[test]
fn csv_has_one_row_per_sample_and_empty_cells_for_unknown_values() {
    let text = to_csv(&samples());
    let rows: Vec<Vec<&str>> = text.lines().map(|line| line.split(',').collect()).collect();
    assert_eq!(rows.len(), 3);
    assert!(rows.iter().all(|row| row.len() == FIELDS.len() + 2));
    let column = |name: &str| rows[0].iter().position(|heading| *heading == name).unwrap();
    assert_eq!(rows[1][column("cpu_ratio")], "0.375");
    assert_eq!(rows[1][column("core1_ratio")], "0.5");
    assert_eq!(rows[1][column("network_sent_bytes_per_second")], "");
    assert_eq!(rows[2][column("load1")], "");
}

#[test]
fn json_has_one_object_per_sample() {
    let parsed: serde_json::Value = serde_json::from_str(&to_json(&samples())).unwrap();
    assert_eq!(parsed[0]["battery_ratio"], 0.8);
    assert_eq!(parsed[0]["core_ratios"], serde_json::json!([0.25, 0.5]));
    assert!(parsed[1]["hottest_celsius"].is_null());
}

#[test]
fn existing_files_are_never_overwritten() {
    let directory = TestDirectory::new();
    let first = save(&samples(), Format::Csv, directory.path()).unwrap();
    let second = save(&samples(), Format::Csv, directory.path()).unwrap();
    assert!(first.ends_with("pulse-metrics-7.csv") && second.ends_with("pulse-metrics-7-1.csv"));
    assert_eq!(fs::read(first).unwrap(), fs::read(second).unwrap());
    assert!(save(&[], Format::Json, &directory.path().join("missing")).is_err());
}
