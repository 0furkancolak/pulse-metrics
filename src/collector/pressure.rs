//! Whether programs are held up by a lack of memory. Free memory alone does not show that.

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
pub use linux::read;

/// The kernel's own judgement, the one Activity Monitor draws in green, yellow and red.
#[cfg(target_os = "macos")]
pub fn read() -> Option<crate::snapshot::MemoryPressure> {
    use crate::snapshot::MemoryPressure;

    let output = std::process::Command::new("/usr/sbin/sysctl")
        .args(["-n", "kern.memorystatus_vm_pressure_level"])
        .output()
        .ok()?;
    match String::from_utf8_lossy(&output.stdout).trim() {
        "1" => Some(MemoryPressure::Normal),
        "2" => Some(MemoryPressure::Warning),
        "4" => Some(MemoryPressure::Critical),
        _ => None,
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn read() -> Option<crate::snapshot::MemoryPressure> {
    None
}
