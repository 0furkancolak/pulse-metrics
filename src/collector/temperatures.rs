use std::collections::BTreeMap;

use sysinfo::Component;

use crate::snapshot::Temperature;

#[cfg(test)]
mod tests;

/// Sensors that are not connected report values far outside of this.
const PLAUSIBLE_CELSIUS: std::ops::RangeInclusive<f64> = -50.0..=150.0;

pub fn read(components: &[Component]) -> Vec<Temperature> {
    unique_by_sensor(components.iter().filter_map(|component| {
        Some(Temperature { sensor: component.label().to_owned(), celsius: component.temperature()?.into() })
    }))
}

/// Sensor names can repeat and Prometheus rejects repeated series, so the hottest one stands for
/// all of its name.
fn unique_by_sensor(readings: impl Iterator<Item = Temperature>) -> Vec<Temperature> {
    let mut hottest: BTreeMap<String, f64> = BTreeMap::new();
    for reading in readings.filter(|reading| PLAUSIBLE_CELSIUS.contains(&reading.celsius)) {
        let known = hottest.entry(reading.sensor).or_insert(reading.celsius);
        *known = known.max(reading.celsius);
    }
    hottest.into_iter().map(|(sensor, celsius)| Temperature { sensor, celsius }).collect()
}
