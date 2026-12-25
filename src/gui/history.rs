use std::collections::VecDeque;

use super::rates::Rates;
use super::state::COLLECTION_INTERVAL;
use crate::snapshot::LoadAverage;

#[cfg(test)]
mod tests;

/// Fifteen minutes at one sample per second.
const MAX_SAMPLES: usize = 15 * 60 + 1;
/// A longer pause, for example because the machine slept, is drawn as a hole.
const MAX_GAP_SECONDS: f64 = COLLECTION_INTERVAL.as_secs_f64() * 3.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub unix_seconds: f64,
    pub cpu_ratio: f64,
    pub core_ratios: Vec<f64>,
    pub memory_used_bytes: u64,
    pub load: Option<LoadAverage>,
    /// Missing for the first sample, a rate needs two.
    pub rates: Option<Rates>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub unix_seconds: f64,
    pub value: f64,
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

    pub fn since(&self, unix_seconds: f64) -> impl Iterator<Item = &Sample> {
        self.samples.iter().filter(move |sample| sample.unix_seconds >= unix_seconds)
    }

    /// The sample taken closest to a moment, if one was taken around then.
    pub fn nearest(&self, unix_seconds: f64) -> Option<&Sample> {
        let distance = |sample: &Sample| (sample.unix_seconds - unix_seconds).abs();
        let nearest = self.samples.iter().min_by(|a, b| distance(a).total_cmp(&distance(b)))?;
        (distance(nearest) <= MAX_GAP_SECONDS).then_some(nearest)
    }

    /// One line per uninterrupted stretch of values.
    pub fn lines(&self, since: f64, value: impl Fn(&Sample) -> Option<f64>) -> Vec<Vec<Point>> {
        let mut lines: Vec<Vec<Point>> = Vec::new();
        for sample in self.since(since) {
            let Some(value) = value(sample) else { continue };
            let point = Point { unix_seconds: sample.unix_seconds, value };
            match lines.last_mut() {
                Some(line) if continues(line, point) => line.push(point),
                _ => lines.push(vec![point]),
            }
        }
        lines
    }
}

fn continues(line: &[Point], next: Point) -> bool {
    line.last().is_some_and(|last| next.unix_seconds - last.unix_seconds <= MAX_GAP_SECONDS)
}
