use super::*;

const CONNECTED: u8 = 1;

fn battery(line: u8, flag: u8, percent: u8) -> Option<Battery> {
    let status = SYSTEM_POWER_STATUS {
        ACLineStatus: line,
        BatteryFlag: flag,
        BatteryLifePercent: percent,
        ..Default::default()
    };
    describe(&status)
}

#[test]
fn the_state_follows_the_charger_and_the_flag() {
    let half = |state| Some(Battery { charge_ratio: 0.5, state });
    assert_eq!(battery(RUNS_ON_BATTERY, 0, 50), half(BatteryState::Discharging));
    assert_eq!(battery(CONNECTED, CHARGING, 50), half(BatteryState::Charging));
    assert_eq!(battery(CONNECTED, 0, 50), half(BatteryState::Idle));
}

#[test]
fn a_missing_or_unknown_battery_is_not_shown() {
    assert_eq!(battery(CONNECTED, NO_BATTERY, 255), None);
    assert_eq!(battery(CONNECTED, UNKNOWN_FLAG, 255), None);
    assert_eq!(battery(RUNS_ON_BATTERY, 0, 255), None);
}
