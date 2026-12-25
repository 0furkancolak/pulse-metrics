use super::super::history::FreeSpace;
use super::*;

const MEBIBYTE: u64 = 1 << 20;

/// One sample per minute.
fn samples(minutes: u64, available: impl Fn(u64) -> u64) -> Vec<Sample> {
    let sample = |minute| Sample {
        unix_seconds: minute as f64 * 60.0,
        free_space: vec![FreeSpace { mountpoint: "/".into(), available_bytes: available(minute) }],
        ..Sample::default()
    };
    (0..=minutes).map(sample).collect()
}

fn forecast(samples: &[Sample]) -> Option<Forecast> {
    fill_time(samples.iter(), "/")
}

#[test]
fn a_steadily_filling_disk_has_a_date() {
    // 10 MiB per minute, 14400 MiB per day, with two days left at the end.
    let filling = samples(20, |minute| (28_800 + (20 - minute) * 10) * MEBIBYTE);
    let forecast = forecast(&filling).unwrap();
    assert!((forecast.days - 2.0).abs() < 0.001, "{forecast:?}");
    assert_eq!(forecast.describe(), "Estimate: full in 2 days at the rate of the last 20 min");
}

#[test]
fn the_last_day_is_counted_in_hours() {
    let forecast = Forecast { days: 0.25, observed_minutes: 30 };
    assert!(forecast.describe().contains("full in 6 h"));
}

#[test]
fn a_single_day_is_not_plural() {
    let forecast = Forecast { days: 1.2, observed_minutes: 30 };
    assert!(forecast.describe().contains("full in 1 day at"));
}

#[test]
fn there_is_no_guess_without_a_trend() {
    assert_eq!(forecast(&samples(20, |_| 5000 * MEBIBYTE)), None);
    assert_eq!(forecast(&samples(20, |minute| (5000 + minute * 10) * MEBIBYTE)), None);
    assert_eq!(forecast(&samples(5, |minute| (5000 - minute * 10) * MEBIBYTE)), None);
    assert_eq!(forecast(&samples(20, |minute| (1 << 40) - minute * MEBIBYTE)), None);
    assert_eq!(forecast(&[]), None);
}
