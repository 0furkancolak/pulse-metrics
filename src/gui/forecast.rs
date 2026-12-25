//! Guesses when a disk will be full, from how its free space changed.

use super::history::Sample;
use crate::units::format_count;

#[cfg(test)]
mod tests;

/// Shorter observations say more about a single download than about a trend.
const MIN_OBSERVED_SECONDS: f64 = 600.0;
/// Slower changes are background noise.
const MIN_CONSUMED_BYTES: f64 = (16 << 20) as f64;
const DAY_SECONDS: f64 = 86_400.0;
const MAX_DAYS: f64 = 365.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Forecast {
    pub days: f64,
    pub observed_minutes: u64,
}

impl Forecast {
    /// Says that it is a guess and what the guess rests on.
    pub fn describe(self) -> String {
        let time = match self.days {
            days if days < 1.0 => format!("{:.0} h", (days * 24.0).max(1.0)),
            days => format_count(days.round() as usize, "day", "days"),
        };
        format!("Estimate: full in {time} at the rate of the last {} min", self.observed_minutes)
    }
}

pub fn fill_time<'a>(samples: impl Iterator<Item = &'a Sample>, mountpoint: &str) -> Option<Forecast> {
    let points: Vec<(f64, f64)> = samples.filter_map(|sample| free_bytes(sample, mountpoint)).collect();
    let (first, last) = (points.first()?, points.last()?);
    let observed = last.0 - first.0;
    if observed < MIN_OBSERVED_SECONDS {
        return None;
    }
    let consumed_per_second = -slope(&points);
    if consumed_per_second * observed < MIN_CONSUMED_BYTES {
        return None;
    }
    let days = last.1 / consumed_per_second / DAY_SECONDS;
    (days <= MAX_DAYS).then_some(Forecast { days, observed_minutes: (observed / 60.0) as u64 })
}

fn free_bytes(sample: &Sample, mountpoint: &str) -> Option<(f64, f64)> {
    let space = sample.free_space.iter().find(|space| space.mountpoint == mountpoint)?;
    Some((sample.unix_seconds, space.available_bytes as f64))
}

/// Least squares, so that a file that is written and deleted again matters little.
fn slope(points: &[(f64, f64)]) -> f64 {
    let count = points.len() as f64;
    let mean = |select: fn(&(f64, f64)) -> f64| points.iter().map(select).sum::<f64>() / count;
    let (mean_time, mean_bytes) = (mean(|point| point.0), mean(|point| point.1));
    let (mut covariance, mut variance) = (0.0, 0.0);
    for (time, bytes) in points {
        covariance += (time - mean_time) * (bytes - mean_bytes);
        variance += (time - mean_time).powi(2);
    }
    if variance > 0.0 { covariance / variance } else { 0.0 }
}
