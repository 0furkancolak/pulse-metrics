use super::*;

fn reading(sensor: &str, celsius: f64) -> Temperature {
    Temperature { sensor: sensor.into(), celsius }
}

#[test]
fn repeated_sensors_keep_the_hottest_and_nonsense_is_dropped() {
    let readings = [
        reading("nvme", 41.0),
        reading("cpu", 60.0),
        reading("cpu", 72.5),
        reading("unplugged", -273.0),
        reading("broken", f64::NAN),
    ];
    assert_eq!(unique_by_sensor(readings.into_iter()), [reading("cpu", 72.5), reading("nvme", 41.0)]);
}
