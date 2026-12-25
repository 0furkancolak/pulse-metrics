//! Decides which measurements are past the limits the user chose.

use std::collections::{HashMap, VecDeque};
use std::fmt;

use crate::snapshot::{BatteryState, Snapshot};
use crate::units::printable;

#[cfg(test)]
mod tests;

/// A limit without a value is not checked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Thresholds {
    pub cpu_ratio: Option<f64>,
    pub memory_ratio: Option<f64>,
    pub swap_ratio: Option<f64>,
    pub disk_ratio: Option<f64>,
    /// The only lower limit, checked while the battery is being used.
    pub battery_ratio: Option<f64>,
    pub temperature_celsius: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Subject {
    Cpu,
    Memory,
    Swap,
    Disk(String),
    Battery,
    Sensor(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Alert {
    pub subject: Subject,
    value: f64,
    limit: f64,
}

impl fmt::Display for Alert {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (value, limit) = (self.value * 100.0, self.limit * 100.0);
        match &self.subject {
            Subject::Cpu => write!(f, "CPU is {value:.0}% busy, the limit is {limit:.0}%"),
            Subject::Memory => write!(f, "Memory is {value:.0}% used, the limit is {limit:.0}%"),
            Subject::Swap => write!(f, "Swap is {value:.0}% used, the limit is {limit:.0}%"),
            Subject::Disk(mountpoint) => {
                write!(f, "Disk {} is {value:.0}% full, the limit is {limit:.0}%", printable(mountpoint))
            }
            Subject::Battery => write!(f, "Battery is at {value:.0}%, the limit is {limit:.0}%"),
            Subject::Sensor(sensor) => {
                let sensor = printable(sensor);
                write!(f, "{sensor} is at {:.0} °C, the limit is {:.0} °C", self.value, self.limit)
            }
        }
    }
}

/// `cpu_ratio` is separate because a program that keeps running can judge a longer time than the
/// one between two collections.
pub fn check(thresholds: &Thresholds, snapshot: &Snapshot, cpu_ratio: Option<f64>) -> Vec<Alert> {
    let memory = &snapshot.memory;
    let memory_used = used_ratio(memory.total_bytes, memory.available_bytes);
    let swap_used = used_ratio(memory.swap_total_bytes, memory.swap_free_bytes);
    let mut alerts = Vec::new();
    alerts.extend(cpu_ratio.and_then(|ratio| above(Subject::Cpu, ratio, thresholds.cpu_ratio)));
    alerts.extend(above(Subject::Memory, memory_used, thresholds.memory_ratio));
    alerts.extend(above(Subject::Swap, swap_used, thresholds.swap_ratio));
    alerts.extend(snapshot.filesystems.iter().filter_map(|filesystem| {
        let used = used_ratio(filesystem.size_bytes, filesystem.available_bytes);
        above(Subject::Disk(filesystem.mountpoint.clone()), used, thresholds.disk_ratio)
    }));
    alerts.extend(snapshot.temperatures.iter().filter_map(|reading| {
        above(Subject::Sensor(reading.sensor.clone()), reading.celsius, thresholds.temperature_celsius)
    }));
    alerts.extend(low_battery(thresholds, snapshot));
    alerts
}

fn above(subject: Subject, value: f64, limit: Option<f64>) -> Option<Alert> {
    let limit = limit?;
    (value >= limit).then_some(Alert { subject, value, limit })
}

fn low_battery(thresholds: &Thresholds, snapshot: &Snapshot) -> Option<Alert> {
    let (battery, limit) = (snapshot.battery?, thresholds.battery_ratio?);
    let is_low = battery.state == BatteryState::Discharging && battery.charge_ratio <= limit;
    is_low.then_some(Alert { subject: Subject::Battery, value: battery.charge_ratio, limit })
}

pub fn used_ratio(total: u64, available: u64) -> f64 {
    if total == 0 { 0.0 } else { total.saturating_sub(available) as f64 / total as f64 }
}

/// Averages CPU usage over a minute, so that starting a program is not an alert.
#[derive(Default)]
pub struct SustainedCpu {
    readings: VecDeque<(f64, f64)>,
}

impl SustainedCpu {
    const WINDOW_SECONDS: f64 = 60.0;
    /// Collections do not happen at exact moments.
    const TOLERANCE_SECONDS: f64 = 5.0;

    /// Returns nothing until a whole minute has been seen.
    pub fn add(&mut self, unix_seconds: f64, ratio: f64) -> Option<f64> {
        let clock_was_set_back = self.readings.back().is_some_and(|(latest, _)| *latest > unix_seconds);
        if clock_was_set_back {
            self.readings.clear();
        }
        self.readings.push_back((unix_seconds, ratio));
        while self.readings.front().is_some_and(|(oldest, _)| unix_seconds - oldest > Self::WINDOW_SECONDS) {
            self.readings.pop_front();
        }
        let covered = unix_seconds - self.readings.front()?.0;
        let sum: f64 = self.readings.iter().map(|(_, ratio)| ratio).sum();
        (covered >= Self::WINDOW_SECONDS - Self::TOLERANCE_SECONDS)
            .then_some(sum / self.readings.len() as f64)
    }
}

/// Picks the alerts worth interrupting someone for.
#[derive(Default)]
pub struct NewAlerts {
    last_seen: HashMap<Subject, f64>,
}

impl NewAlerts {
    /// A value that hovers around its limit is one alert, not many.
    const QUIET_SECONDS: f64 = 300.0;

    pub fn pick(&mut self, alerts: &[Alert], unix_seconds: f64) -> Vec<Alert> {
        let is_recent = |seen: f64| (0.0..Self::QUIET_SECONDS).contains(&(unix_seconds - seen));
        self.last_seen.retain(|_, seen| is_recent(*seen));
        alerts
            .iter()
            .filter(|alert| self.last_seen.insert(alert.subject.clone(), unix_seconds).is_none())
            .cloned()
            .collect()
    }
}
