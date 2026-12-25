use std::time::Duration;

use super::history::{History, Sample};
use super::rates::Rates;
use crate::ranking::{self, ProcessOrder};
use crate::snapshot::{Process, Snapshot};

#[cfg(test)]
mod tests;

pub const COLLECTION_INTERVAL: Duration = Duration::from_secs(1);
const LISTED_PROCESSES: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimeRange {
    OneMinute,
    FiveMinutes,
    FifteenMinutes,
}

impl TimeRange {
    pub const ALL: [Self; 3] = [Self::OneMinute, Self::FiveMinutes, Self::FifteenMinutes];

    pub fn seconds(self) -> f64 {
        match self {
            Self::OneMinute => 60.0,
            Self::FiveMinutes => 300.0,
            Self::FifteenMinutes => 900.0,
        }
    }

    pub fn shortcut(self) -> &'static str {
        match self {
            Self::OneMinute => "1",
            Self::FiveMinutes => "2",
            Self::FifteenMinutes => "3",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::OneMinute => "1 min",
            Self::FiveMinutes => "5 min",
            Self::FifteenMinutes => "15 min",
        }
    }

    /// Labels for the start, middle and end of the time axis.
    pub fn axis_labels(self) -> [&'static str; 3] {
        match self {
            Self::OneMinute => ["1 min ago", "30 s ago", "now"],
            Self::FiveMinutes => ["5 min ago", "2.5 min ago", "now"],
            Self::FifteenMinutes => ["15 min ago", "7.5 min ago", "now"],
        }
    }
}

/// Everything the window shows, apart from how it looks.
pub struct Dashboard {
    pub range: TimeRange,
    pub process_order: ProcessOrder,
    pub history: History,
    latest: Option<Snapshot>,
    /// Position of the pointer over a chart, from 0 at the oldest edge to 1 at the newest.
    pointer: Option<f64>,
}

impl Dashboard {
    pub fn new() -> Self {
        Self {
            range: TimeRange::OneMinute,
            process_order: ProcessOrder::Cpu,
            history: History::default(),
            latest: None,
            pointer: None,
        }
    }

    pub fn record(&mut self, snapshot: Snapshot) {
        self.history.push(Sample {
            unix_seconds: snapshot.collection.finished_at_unix_seconds,
            cpu_ratio: snapshot.cpu.average_ratio,
            core_ratios: snapshot.cpu.core_ratios.clone(),
            memory_used_bytes: snapshot.memory.total_bytes.saturating_sub(snapshot.memory.available_bytes),
            load: snapshot.load,
            rates: self.latest.as_ref().and_then(|earlier| Rates::between(earlier, &snapshot)),
        });
        self.latest = Some(snapshot);
    }

    pub fn latest(&self) -> Option<&Snapshot> {
        self.latest.as_ref()
    }

    /// The moment at the left edge of every chart.
    pub fn oldest_visible(&self) -> f64 {
        self.newest_visible() - self.range.seconds()
    }

    /// The moment at the right edge of every chart.
    pub fn newest_visible(&self) -> f64 {
        self.history.newest().map_or(0.0, |sample| sample.unix_seconds)
    }

    /// Returns whether anything changed.
    pub fn move_pointer(&mut self, position: Option<f64>) -> bool {
        let position = position.map(|position| position.clamp(0.0, 1.0));
        std::mem::replace(&mut self.pointer, position) != position
    }

    pub fn pointed_sample(&self) -> Option<&Sample> {
        let moment = self.oldest_visible() + self.pointer? * self.range.seconds();
        self.history.nearest(moment).filter(|sample| sample.unix_seconds >= self.oldest_visible())
    }

    /// The sample whose values are written next to the charts.
    pub fn described_sample(&self) -> Option<&Sample> {
        self.pointed_sample().or_else(|| self.history.newest())
    }

    pub fn described_moment(&self) -> String {
        let age = self.pointed_sample().map(|sample| self.newest_visible() - sample.unix_seconds);
        match age.map(|age| age.round() as u64) {
            None | Some(0) => "now".to_owned(),
            Some(seconds @ 1..60) => format!("{seconds} s ago"),
            Some(seconds) => format!("{} min {} s ago", seconds / 60, seconds % 60),
        }
    }

    pub fn top_processes(&self) -> Vec<Process> {
        let processes = self.latest.as_ref().and_then(|snapshot| snapshot.processes.as_deref());
        ranking::top(processes.unwrap_or_default(), self.process_order, LISTED_PROCESSES)
    }

    pub fn process(&self, pid: u32) -> Option<&Process> {
        self.latest.as_ref()?.processes.as_ref()?.iter().find(|process| process.pid == pid)
    }
}
