//! Axis limits and labels.

use crate::units::format_bytes;

#[cfg(test)]
mod tests;

const SMALLEST_RATE_LIMIT: u64 = 1024;

#[derive(Debug, PartialEq)]
pub struct Axis {
    pub limit: f64,
    /// From the limit down to zero, evenly spaced.
    pub labels: [String; 3],
}

pub fn percent_axis() -> Axis {
    Axis { limit: 1.0, labels: ["100%", "50%", "0%"].map(String::from) }
}

pub fn memory_axis(total_bytes: u64) -> Axis {
    Axis {
        limit: total_bytes.max(1) as f64,
        labels: [format_bytes(total_bytes), format_bytes(total_bytes / 2), "0".into()],
    }
}

/// Whole and half numbers stay readable because the limit is a power of two.
pub fn load_axis(peak: f64) -> Axis {
    let limit = (peak.ceil() as u32).checked_next_power_of_two().unwrap_or(u32::MAX);
    let limit = f64::from(limit);
    Axis { limit, labels: [limit.to_string(), (limit / 2.0).to_string(), "0".into()] }
}

/// Powers of two are round numbers in binary units, and so are their halves.
pub fn rate_axis(peak: f64) -> Axis {
    let limit = (peak.ceil() as u64).max(SMALLEST_RATE_LIMIT).checked_next_power_of_two().unwrap_or(u64::MAX);
    Axis { limit: limit as f64, labels: [format_round_rate(limit), format_round_rate(limit / 2), "0".into()] }
}

fn format_round_rate(bytes: u64) -> String {
    format!("{}/s", format_bytes(bytes).replace(".0 ", " "))
}

pub fn format_rate(bytes_per_second: f64) -> String {
    format!("{}/s", format_bytes(bytes_per_second.round() as u64))
}

pub fn format_percent(ratio: f64) -> String {
    format!("{:.1}%", ratio * 100.0)
}
