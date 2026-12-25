use super::*;
use crate::snapshot::fixture::sample_snapshot;

fn messages(thresholds: Thresholds, cpu_ratio: Option<f64>) -> Vec<String> {
    check(&thresholds, &sample_snapshot(), cpu_ratio).iter().map(Alert::to_string).collect()
}

#[test]
fn nothing_is_checked_without_limits() {
    assert!(messages(Thresholds::default(), Some(1.0)).is_empty());
}

#[test]
fn each_exceeded_limit_is_explained() {
    let thresholds = Thresholds {
        cpu_ratio: Some(0.9),
        memory_ratio: Some(0.7),
        swap_ratio: Some(0.5),
        disk_ratio: Some(0.6),
        battery_ratio: Some(0.8),
        temperature_celsius: Some(60.0),
    };
    let expected = [
        "CPU is 95% busy, the limit is 90%",
        "Memory is 75% used, the limit is 70%",
        "Swap is 50% used, the limit is 50%",
        "Disk /mnt/my \"disk\"\u{fffd} is 60% full, the limit is 60%",
        "cpu is at 62 °C, the limit is 60 °C",
        "Battery is at 80%, the limit is 80%",
    ];
    assert_eq!(messages(thresholds, Some(0.95)), expected);
}

#[test]
fn values_within_their_limits_are_quiet() {
    let thresholds = Thresholds {
        cpu_ratio: Some(0.9),
        memory_ratio: Some(0.8),
        battery_ratio: Some(0.5),
        ..Thresholds::default()
    };
    assert!(messages(thresholds.clone(), Some(0.5)).is_empty());
    assert!(messages(thresholds, None).is_empty());
}

#[test]
fn a_charging_battery_is_never_low() {
    let mut snapshot = sample_snapshot();
    snapshot.battery.as_mut().unwrap().state = BatteryState::Charging;
    let thresholds = Thresholds { battery_ratio: Some(1.0), ..Thresholds::default() };
    assert!(check(&thresholds, &snapshot, None).is_empty());
}

#[test]
fn cpu_usage_is_judged_over_a_minute() {
    let mut cpu = SustainedCpu::default();
    let averages: Vec<_> = (0..=60).map(|second| cpu.add(f64::from(second), 1.0)).collect();
    assert_eq!(averages[30], None);
    assert_eq!(averages[60], Some(1.0));
    for second in 61..=90 {
        cpu.add(f64::from(second), 0.0);
    }
    assert!((cpu.add(91.0, 0.0).unwrap() - 0.5).abs() < 0.05);
    assert_eq!(cpu.add(5.0, 1.0), None);
}

#[test]
fn a_hovering_value_is_one_new_alert() {
    let thresholds = Thresholds { memory_ratio: Some(0.7), ..Thresholds::default() };
    let alerts = check(&thresholds, &sample_snapshot(), None);
    let mut new = NewAlerts::default();
    assert_eq!(new.pick(&alerts, 1000.0).len(), 1);
    assert!(new.pick(&[], 1100.0).is_empty());
    assert!(new.pick(&alerts, 1200.0).is_empty());
    assert!(new.pick(&alerts, 1400.0).is_empty());
    assert_eq!(new.pick(&alerts, 1800.0).len(), 1);
}
