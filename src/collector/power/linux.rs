use std::fs;
use std::path::Path;

use super::{combine, ratio_from_percent};
use crate::snapshot::{Battery, BatteryState};

#[cfg(test)]
mod tests;

const POWER_SUPPLIES: &str = "/sys/class/power_supply";

pub fn read() -> Option<Battery> {
    read_from(Path::new(POWER_SUPPLIES))
}

fn read_from(directory: &Path) -> Option<Battery> {
    let entries = fs::read_dir(directory).ok()?;
    let batteries: Vec<Battery> = entries.flatten().filter_map(|entry| read_supply(&entry.path())).collect();
    combine(&batteries)
}

fn read_supply(supply: &Path) -> Option<Battery> {
    let attribute = |name| fs::read_to_string(supply.join(name)).ok().map(|text| text.trim().to_owned());
    // Mice and headsets with a battery also appear here, marked with the scope "Device".
    let is_system_battery =
        attribute("type")? == "Battery" && attribute("scope").as_deref() != Some("Device");
    if !is_system_battery {
        return None;
    }
    let state = match attribute("status").as_deref() {
        Some("Charging") => BatteryState::Charging,
        Some("Discharging") => BatteryState::Discharging,
        _ => BatteryState::Idle,
    };
    Some(Battery { charge_ratio: ratio_from_percent(&attribute("capacity")?)?, state })
}
