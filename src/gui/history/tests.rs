use super::*;

fn sample(unix_seconds: f64) -> Sample {
    Sample { unix_seconds, cpu_ratio: 0.5, ..Sample::default() }
}

fn history(times: impl IntoIterator<Item = f64>) -> History {
    let mut history = History::default();
    times.into_iter().for_each(|time| history.push(sample(time)));
    history
}

fn times(history: &History) -> Vec<f64> {
    history.within(Period { start: f64::MIN, end: f64::MAX }).map(|sample| sample.unix_seconds).collect()
}

fn from(start: f64) -> Period {
    Period { start, end: start + 100.0 }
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
    let lines = history([1.0, 2.0, 60.0, 61.0]).lines(from(2.0), |sample| Some(sample.cpu_ratio));
    let starts: Vec<f64> = lines.iter().map(|line| line[0].unix_seconds).collect();
    assert_eq!(starts, [2.0, 60.0]);
    assert_eq!(lines[1].len(), 2);
}

#[test]
fn samples_without_the_value_are_skipped() {
    assert!(
        history([1.0, 2.0])
            .lines(from(0.0), |sample| sample.rates.as_ref().map(|rates| rates.disk.incoming))
            .is_empty()
    );
}

#[test]
fn nearest_ignores_moments_without_samples() {
    let history = history([10.0, 11.0]);
    assert_eq!(history.nearest(10.4).unwrap().unix_seconds, 10.0);
    assert_eq!(history.nearest(2.0), None);
}

#[test]
fn long_ranges_are_thinned_out_but_keep_their_peaks() {
    let mut history = history((0..3600).map(f64::from));
    history.samples[1800].cpu_ratio = 1.0;
    let lines = history.lines(Period { start: 0.0, end: 3600.0 }, |sample| Some(sample.cpu_ratio));
    assert_eq!(lines.len(), 1);
    assert!(lines[0].len() <= MAX_POINTS + 1);
    assert!(lines[0].contains(&Point { unix_seconds: 1800.0, value: 1.0 }));
}

#[test]
fn only_the_heaviest_processes_are_remembered() {
    let process = |pid: u32| Process {
        pid,
        name: "p".into(),
        cpu_ratio: f64::from(pid),
        resident_bytes: u64::from(1000 - pid),
        running_seconds: Some(0),
    };
    let processes: Vec<Process> = (0..100).map(process).collect();
    let kept = heaviest(&processes);
    assert_eq!(kept.len(), KEPT_PROCESSES * 2);
    assert!(kept.iter().any(|process| process.pid == 99) && kept.iter().any(|process| process.pid == 0));
}
