//! Battery state, from what each operating system offers without an extra library.

#[cfg(any(not(windows), test))]
use crate::snapshot::{Battery, BatteryState};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(any(target_os = "macos", test))]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::read;
#[cfg(target_os = "macos")]
pub use macos::read;
#[cfg(windows)]
pub use windows::read;

/// Several batteries are shown as one, which is how people think about a laptop.
#[cfg(any(not(windows), test))]
fn combine(batteries: &[Battery]) -> Option<Battery> {
    let first = batteries.first()?;
    let total: f64 = batteries.iter().map(|battery| battery.charge_ratio).sum();
    // While one battery is used, the others report that they are idle.
    let active = batteries.iter().find(|battery| battery.state != BatteryState::Idle).unwrap_or(first);
    Some(Battery { charge_ratio: total / batteries.len() as f64, state: active.state })
}

#[cfg(any(not(windows), test))]
fn ratio_from_percent(text: &str) -> Option<f64> {
    let percent: f64 = text.trim().parse().ok()?;
    (0.0..=100.0).contains(&percent).then_some(percent / 100.0)
}
