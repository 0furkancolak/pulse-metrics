use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

use crate::snapshot::{Battery, BatteryState};

#[cfg(test)]
mod tests;

const RUNS_ON_BATTERY: u8 = 0;
/// Bits of the battery flag.
const CHARGING: u8 = 8;
const NO_BATTERY: u8 = 128;
/// Windows sets every bit when it knows nothing about the battery.
const UNKNOWN_FLAG: u8 = 255;

/// Windows already combines several batteries into one.
pub fn read() -> Option<Battery> {
    let mut status = SYSTEM_POWER_STATUS::default();
    // SAFETY: the pointer is valid for the whole call, which only fills the structure.
    let succeeded = unsafe { GetSystemPowerStatus(&mut status) } != 0;
    if succeeded { describe(&status) } else { None }
}

fn describe(status: &SYSTEM_POWER_STATUS) -> Option<Battery> {
    let flag = status.BatteryFlag;
    // An unknown charge is reported as 255 percent.
    if flag == UNKNOWN_FLAG || flag & NO_BATTERY != 0 || status.BatteryLifePercent > 100 {
        return None;
    }
    let state = if flag & CHARGING != 0 {
        BatteryState::Charging
    } else if status.ACLineStatus == RUNS_ON_BATTERY {
        BatteryState::Discharging
    } else {
        BatteryState::Idle
    };
    Some(Battery { charge_ratio: f64::from(status.BatteryLifePercent) / 100.0, state })
}
