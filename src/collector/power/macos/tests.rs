use super::*;

fn report(battery: &str) -> String {
    format!("Now drawing from 'Battery Power'\n -InternalBattery-0 (id=4653155)\t{battery} present: true\n")
}

#[test]
fn every_state_is_recognised() {
    for (text, state) in [
        ("95%; discharging; 4:11 remaining", BatteryState::Discharging),
        ("95%; charging; 0:40 remaining", BatteryState::Charging),
        ("95%; finishing charge; 0:05 remaining", BatteryState::Charging),
        ("95%; charged; 0:00 remaining", BatteryState::Idle),
        ("95%; AC attached; not charging", BatteryState::Idle),
    ] {
        assert_eq!(parse(&report(text)), Some(Battery { charge_ratio: 0.95, state }), "{text}");
    }
}

#[test]
fn a_desktop_has_no_battery() {
    assert_eq!(parse("Now drawing from 'AC Power'\n"), None);
    assert_eq!(parse(&report("(no estimate)")), None);
}
