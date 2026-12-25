use std::fs;

use crate::snapshot::MemoryPressure;

#[cfg(test)]
mod tests;

const PRESSURE_FILE: &str = "/proc/pressure/memory";
/// Share of the last 10 seconds, in percent, during which some program waited for memory.
const WARNING_SOME_PERCENT: f64 = 10.0;
/// The same for all programs at once, so nothing useful happened meanwhile.
const CRITICAL_FULL_PERCENT: f64 = 10.0;

pub fn read() -> Option<MemoryPressure> {
    parse(&fs::read_to_string(PRESSURE_FILE).ok()?)
}

fn parse(report: &str) -> Option<MemoryPressure> {
    let some = stalled_percent(report, "some")?;
    let full = stalled_percent(report, "full")?;
    Some(if full >= CRITICAL_FULL_PERCENT {
        MemoryPressure::Critical
    } else if some >= WARNING_SOME_PERCENT {
        MemoryPressure::Warning
    } else {
        MemoryPressure::Normal
    })
}

fn stalled_percent(report: &str, kind: &str) -> Option<f64> {
    let line = report.lines().find(|line| line.starts_with(kind))?;
    line.split(' ').find_map(|field| field.strip_prefix("avg10="))?.parse().ok()
}
