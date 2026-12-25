use std::collections::VecDeque;

use super::state::COLLECTION_INTERVAL;
use crate::alerts::used_ratio;
use crate::ranking::{self, ProcessOrder};
use crate::rates::Rates;
use crate::snapshot::{LoadAverage, Process, Snapshot};

#[cfg(test)]
mod tests;

pub const SPAN_SECONDS: f64 = 3600.0;
/// One hour at one sample per second.
const MAX_SAMPLES: usize = SPAN_SECONDS as usize + 1;
/// A longer pause, for example because the machine slept, is drawn as a hole.
const MAX_GAP_SECONDS: f64 = COLLECTION_INTERVAL.as_secs_f64() * 3.0;
/// More would not be visible, but would have to be drawn.
const MAX_POINTS: usize = 300;
/// Per sample and order. The full list is only kept for the latest moment.
pub const KEPT_PROCESSES: usize = 8;

/// What is remembered of one snapshot.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sample {
    pub unix_seconds: f64,
    pub cpu_ratio: f64,
    pub core_ratios: Vec<f64>,
    pub memory_used_bytes: u64,
    pub swap_used_bytes: u64,
    pub load: Option<LoadAverage>,
    pub hottest_celsius: Option<f64>,
    pub battery_ratio: Option<f64>,
    pub free_space: Vec<FreeSpace>,
    /// Missing for the first sample, a rate needs two.
    pub rates: Option<Rates>,
    /// The heaviest by CPU and by memory.
    pub processes: Vec<Process>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FreeSpace {
    pub mountpoint: String,
    pub available_bytes: u64,
}

impl Sample {
    pub fn new(snapshot: &Snapshot, rates: Option<Rates>) -> Self {
        let memory = &snapshot.memory;
        let free_space = snapshot.filesystems.iter().map(|filesystem| FreeSpace {
            mountpoint: filesystem.mountpoint.clone(),
            available_bytes: filesystem.available_bytes,
        });
        Self {
            unix_seconds: snapshot.collection.finished_at_unix_seconds,
            cpu_ratio: snapshot.cpu.average_ratio,
            core_ratios: snapshot.cpu.core_ratios.clone(),
            memory_used_bytes: memory.total_bytes.saturating_sub(memory.available_bytes),
            swap_used_bytes: memory.swap_total_bytes.saturating_sub(memory.swap_free_bytes),
            load: snapshot.load,
            hottest_celsius: snapshot.temperatures.iter().map(|reading| reading.celsius).reduce(f64::max),
            battery_ratio: snapshot.battery.map(|battery| battery.charge_ratio),
            free_space: free_space.collect(),
            rates,
            processes: heaviest(snapshot.processes.as_deref().unwrap_or_default()),
        }
    }

    pub fn memory_ratio(&self, total_bytes: u64) -> f64 {
        used_ratio(total_bytes, total_bytes.saturating_sub(self.memory_used_bytes))
    }
}

fn heaviest(processes: &[Process]) -> Vec<Process> {
    let mut kept = ranking::top(processes, ProcessOrder::Cpu, KEPT_PROCESSES);
    for process in ranking::top(processes, ProcessOrder::Memory, KEPT_PROCESSES) {
        if kept.iter().all(|known| known.pid != process.pid) {
            kept.push(process);
        }
    }
    kept
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub unix_seconds: f64,
    pub value: f64,
}

/// A stretch of time, both ends included.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Period {
    pub start: f64,
    pub end: f64,
}

impl Period {
    pub fn seconds(self) -> f64 {
        self.end - self.start
    }

    fn contains(self, unix_seconds: f64) -> bool {
        (self.start..=self.end).contains(&unix_seconds)
    }
}

#[derive(Default)]
pub struct History {
    samples: VecDeque<Sample>,
}

impl History {
    pub fn push(&mut self, sample: Sample) {
        if self.newest().is_some_and(|newest| sample.unix_seconds <= newest.unix_seconds) {
            // The clock was set back, so the old times no longer mean anything.
            self.samples.clear();
        }
        if self.samples.len() == MAX_SAMPLES {
            self.samples.pop_front();
        }
        self.samples.push_back(sample);
    }

    pub fn newest(&self) -> Option<&Sample> {
        self.samples.back()
    }

    pub fn oldest(&self) -> Option<&Sample> {
        self.samples.front()
    }

    pub fn within(&self, period: Period) -> impl Iterator<Item = &Sample> {
        self.samples.iter().filter(move |sample| period.contains(sample.unix_seconds))
    }

    /// The sample taken closest to a moment, if one was taken around then.
    pub fn nearest(&self, unix_seconds: f64) -> Option<&Sample> {
        let distance = |sample: &Sample| (sample.unix_seconds - unix_seconds).abs();
        let after = self.samples.partition_point(|sample| sample.unix_seconds < unix_seconds);
        let candidates = [after.checked_sub(1), Some(after)];
        let candidates = candidates.into_iter().flatten().filter_map(|index| self.samples.get(index));
        let nearest = candidates.min_by(|a, b| distance(a).total_cmp(&distance(b)))?;
        (distance(nearest) <= MAX_GAP_SECONDS).then_some(nearest)
    }

    /// One line per uninterrupted stretch of values.
    pub fn lines(&self, period: Period, value: impl Fn(&Sample) -> Option<f64>) -> Vec<Vec<Point>> {
        let mut lines: Vec<Vec<Point>> = Vec::new();
        for sample in self.within(period) {
            let Some(value) = value(sample) else { continue };
            let point = Point { unix_seconds: sample.unix_seconds, value };
            match lines.last_mut() {
                Some(line) if continues(line, point) => line.push(point),
                _ => lines.push(vec![point]),
            }
        }
        let bucket_seconds = period.seconds() / MAX_POINTS as f64;
        lines.into_iter().map(|line| keep_peaks(line, bucket_seconds)).collect()
    }
}

fn continues(line: &[Point], next: Point) -> bool {
    line.last().is_some_and(|last| next.unix_seconds - last.unix_seconds <= MAX_GAP_SECONDS)
}

/// Thins out a line that has more points than can be seen. The highest one of each bucket stays,
/// because an average would hide short peaks.
fn keep_peaks(line: Vec<Point>, bucket_seconds: f64) -> Vec<Point> {
    if bucket_seconds <= COLLECTION_INTERVAL.as_secs_f64() {
        return line;
    }
    // Buckets are aligned to the clock, so that a peak keeps its place while time moves on.
    let bucket = |point: &Point| (point.unix_seconds / bucket_seconds).floor();
    line.chunk_by(|a, b| bucket(a) == bucket(b))
        .filter_map(|points| points.iter().copied().max_by(|a, b| a.value.total_cmp(&b.value)))
        .collect()
}
