#[cfg(target_os = "macos")]
use std::process::Command;

use super::{combine, ratio_from_percent};
use crate::snapshot::{Battery, BatteryState};

#[cfg(test)]
mod tests;

#[cfg(target_os = "macos")]
pub fn read() -> Option<Battery> {
    let output = Command::new("/usr/bin/pmset").args(["-g", "batt"]).output().ok()?;
    parse(&String::from_utf8_lossy(&output.stdout))
}

/// Reads lines such as `-InternalBattery-0 (id=123)`, a tab and `95%; discharging; 4:11 remaining`.
fn parse(report: &str) -> Option<Battery> {
    let batteries: Vec<Battery> = report.lines().filter_map(parse_line).collect();
    combine(&batteries)
}

fn parse_line(line: &str) -> Option<Battery> {
    let (_, description) = line.trim().strip_prefix("-InternalBattery")?.split_once('\t')?;
    let mut parts = description.split(';').map(str::trim);
    let charge_ratio = ratio_from_percent(parts.next()?.strip_suffix('%')?)?;
    let state = match parts.next() {
        Some("charging" | "finishing charge") => BatteryState::Charging,
        Some("discharging") => BatteryState::Discharging,
        _ => BatteryState::Idle,
    };
    Some(Battery { charge_ratio, state })
}
