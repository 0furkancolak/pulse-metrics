use super::*;

fn sample(unix_seconds: f64) -> Sample {
    Sample {
        unix_seconds,
        cpu_ratio: 0.5,
        core_ratios: vec![],
        memory_used_bytes: 0,
        load: None,
        rates: None,
    }
}

fn history(times: impl IntoIterator<Item = f64>) -> History {
    let mut history = History::default();
    times.into_iter().for_each(|time| history.push(sample(time)));
    history
}

fn times(history: &History) -> Vec<f64> {
    history.since(f64::MIN).map(|sample| sample.unix_seconds).collect()
}

#[test]
fn memory_use_is_bounded() {
    let history = history((0..MAX_SAMPLES + 10).map(|time| time as f64));
    assert_eq!(history.samples.len(), MAX_SAMPLES);
    assert_eq!(times(&history)[0], 10.0);
}

#[test]
fn a_clock_set_back_starts_over() {
    assert_eq!(times(&history([100.0, 101.0, 50.0, 51.0])), [50.0, 51.0]);
}

#[test]
fn lines_break_where_samples_are_missing() {
    let lines = history([1.0, 2.0, 60.0, 61.0]).lines(2.0, |sample| Some(sample.cpu_ratio));
    let starts: Vec<f64> = lines.iter().map(|line| line[0].unix_seconds).collect();
    assert_eq!(starts, [2.0, 60.0]);
    assert_eq!(lines[1].len(), 2);
}

#[test]
fn samples_without_the_value_are_skipped() {
    assert!(
        history([1.0, 2.0])
            .lines(0.0, |sample| sample.rates.as_ref().map(|rates| rates.disk.incoming))
            .is_empty()
    );
}

#[test]
fn nearest_ignores_moments_without_samples() {
    let history = history([10.0, 11.0]);
    assert_eq!(history.nearest(10.4).unwrap().unix_seconds, 10.0);
    assert_eq!(history.nearest(2.0), None);
}
