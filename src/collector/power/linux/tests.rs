use super::*;
use crate::test_directory::TestDirectory;

fn supply(directory: &TestDirectory, name: &str, attributes: &[(&str, &str)]) {
    for (attribute, value) in attributes {
        directory.write(&format!("{name}/{attribute}"), &format!("{value}\n"));
    }
}

#[test]
fn a_laptop_battery_is_described() {
    let directory = TestDirectory::new();
    supply(&directory, "AC", &[("type", "Mains"), ("online", "0")]);
    supply(&directory, "mouse", &[("type", "Battery"), ("scope", "Device"), ("capacity", "5")]);
    supply(&directory, "BAT0", &[("type", "Battery"), ("capacity", "80"), ("status", "Discharging")]);
    let expected = Battery { charge_ratio: 0.8, state: BatteryState::Discharging };
    assert_eq!(read_from(directory.path()), Some(expected));
}

#[test]
fn two_batteries_count_as_one() {
    let directory = TestDirectory::new();
    supply(&directory, "BAT0", &[("type", "Battery"), ("capacity", "100"), ("status", "Not charging")]);
    supply(&directory, "BAT1", &[("type", "Battery"), ("capacity", "50"), ("status", "Charging")]);
    let expected = Battery { charge_ratio: 0.75, state: BatteryState::Charging };
    assert_eq!(read_from(directory.path()), Some(expected));
}

#[test]
fn a_machine_without_a_usable_battery_has_none() {
    let directory = TestDirectory::new();
    assert_eq!(read_from(directory.path()), None);
    assert_eq!(read_from(&directory.path().join("missing")), None);
    supply(&directory, "BAT0", &[("type", "Battery"), ("capacity", "many"), ("status", "Full")]);
    assert_eq!(read_from(directory.path()), None);
}
