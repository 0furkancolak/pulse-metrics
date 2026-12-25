use std::fs;

use super::*;
use crate::snapshot::fixture::sample_snapshot;
use crate::test_directory::TestDirectory;

/// A sample with awkward names, as it looks after being written and read.
fn sample(unix_seconds: f64) -> Sample {
    let flow = Flow { incoming: 1000.0, outgoing: 5.0 };
    let device = DeviceFlow { name: "odd\t,=%\u{85}ü".into(), flow };
    let rates = Rates { disk: flow, network: flow, drives: vec![device.clone()], interfaces: vec![device] };
    Sample { unix_seconds, processes: Vec::new(), ..Sample::new(&sample_snapshot(), Some(rates)) }
        .rounded_like_the_file()
}

impl Sample {
    fn rounded_like_the_file(mut self) -> Self {
        self.cpu_ratio = (self.cpu_ratio * 1000.0).round() / 1000.0;
        self
    }
}

#[test]
fn samples_survive_a_restart_without_process_names() {
    let directory = TestDirectory::new();
    let path = directory.path().join("new/history.tsv");
    let (mut archive, earlier) = Archive::open(path.clone(), 100.0).unwrap();
    assert!(earlier.is_empty());
    let empty = Sample { unix_seconds: 101.0, ..Sample::default() };
    archive.append(&sample(100.0)).unwrap();
    archive.append(&empty).unwrap();
    assert!(!fs::read_to_string(&path).unwrap().contains("busy"));
    assert_eq!(Archive::open(path, 200.0).unwrap().1, [sample(100.0), empty]);
}

#[test]
fn only_the_last_hour_is_kept() {
    let directory = TestDirectory::new();
    let path =
        directory.write("history.tsv", &[100.0, 5000.0, 9000.0].map(|time| encode(&sample(time))).concat());
    let times: Vec<f64> =
        Archive::open(path.clone(), 6000.0).unwrap().1.iter().map(|sample| sample.unix_seconds).collect();
    assert_eq!(times, [5000.0]);
    assert_eq!(fs::read_to_string(path).unwrap().lines().count(), 1);
}

#[test]
fn damaged_lines_are_skipped() {
    let directory = TestDirectory::new();
    let good = encode(&sample(100.0));
    let damaged = [&good[..good.len() / 2], "", "2\tfuture", &good.replace("0.375", "NaN"), "1\t1\t1\t1"];
    let path = directory.write("history.tsv", &format!("{}\n{good}", damaged.join("\n")));
    assert_eq!(Archive::open(path, 200.0).unwrap().1.len(), 1);
}

#[test]
fn the_file_stays_below_its_limit() {
    let directory = TestDirectory::new();
    let path = directory.path().join("history.tsv");
    let (mut archive, _) = Archive::open(path.clone(), 0.0).unwrap();
    let mut large = sample(0.0);
    large.core_ratios = vec![0.5; 5000];
    for second in 0..400 {
        large.unix_seconds = f64::from(second);
        archive.append(&large).unwrap();
        assert!(fs::metadata(&path).unwrap().len() <= MAX_FILE_BYTES);
    }
    let kept = Archive::open(path, 400.0).unwrap().1;
    assert_eq!(kept.last().unwrap().unix_seconds, 399.0);
    assert!(kept.len() > 50);
}

#[cfg(unix)]
#[test]
fn other_users_cannot_read_the_history() {
    use std::os::unix::fs::PermissionsExt;

    let directory = TestDirectory::new();
    let path = directory.path().join("history.tsv");
    Archive::open(path.clone(), 0.0).unwrap();
    assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o777, 0o600);
}
