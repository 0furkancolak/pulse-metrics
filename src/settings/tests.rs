use super::*;
use crate::test_directory::TestDirectory;

#[test]
fn every_setting_is_read() {
    let settings = parse(
        "# comment\n\ncpu_percent = 90\nmemory_percent=85%\nswap_percent = 50 # half\ndisk_percent = 95.5\n\
         battery_percent = 15\ntemperature_celsius = 88\nnotifications = on\nkeep_history = on\n",
    )
    .unwrap();
    let expected = Thresholds {
        cpu_ratio: Some(0.9),
        memory_ratio: Some(0.85),
        swap_ratio: Some(0.5),
        disk_ratio: Some(0.955),
        battery_ratio: Some(0.15),
        temperature_celsius: Some(88.0),
    };
    assert_eq!(settings.thresholds, expected);
    assert_eq!(settings.notifications, Switch::On);
    #[cfg(feature = "gui")]
    assert_eq!(settings.keep_history, Switch::On);
}

#[test]
fn problems_name_their_line() {
    for (text, message) in [
        ("cpu_percent = 90\nfast", "line 2: expected `name = value`"),
        ("speed = 9", "line 1: unknown setting \"speed\""),
        ("cpu_percent = 0", "line 1: expected a percentage from 1 to 100, got \"0\""),
        ("disk_percent = NaN", "line 1: expected a percentage from 1 to 100, got \"NaN\""),
        ("temperature_celsius = hot", "line 1: expected degrees Celsius from 1 to 150, got \"hot\""),
        ("notifications = maybe", "line 1: expected on or off, got \"maybe\""),
    ] {
        assert_eq!(parse(text).unwrap_err().to_string(), message);
    }
}

#[test]
fn a_missing_file_sets_nothing_and_a_huge_one_is_refused() {
    let directory = TestDirectory::new();
    assert_eq!(load_from(&directory.path().join("missing")).unwrap(), Settings::default());
    let huge = directory.write("huge", &"#".repeat(MAX_FILE_BYTES as usize + 1));
    assert!(load_from(&huge).unwrap_err().to_string().contains("huge"));
}
