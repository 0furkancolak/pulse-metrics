//! Which filesystems have read and write counters of their own.

use std::collections::BTreeMap;

use sysinfo::Disk;

use crate::snapshot::Drive;

/// One entry per device, so that several mounts of one device are not counted twice.
pub fn read(disks: &[Disk]) -> Vec<Drive> {
    let by_device: BTreeMap<String, Drive> = disks
        .iter()
        .filter(|disk| has_own_counters(disk))
        .map(describe)
        .filter(is_known)
        .map(|drive| (drive.device.clone(), drive))
        .collect();
    by_device.into_values().collect()
}

/// On macOS `sysinfo` reports the counters of the whole physical drive for each of its volumes.
/// The startup volume stands for the internal drive, the other internal volumes would repeat it.
#[cfg(target_os = "macos")]
fn has_own_counters(disk: &Disk) -> bool {
    disk.is_removable() || disk.mount_point() == std::path::Path::new("/")
}

#[cfg(not(target_os = "macos"))]
fn has_own_counters(_disk: &Disk) -> bool {
    true
}

/// On Windows `sysinfo` offers the label of a volume, which is often empty and can repeat.
#[cfg(windows)]
pub fn device_name(disk: &Disk) -> String {
    disk.mount_point().to_string_lossy().into_owned()
}

#[cfg(not(windows))]
pub fn device_name(disk: &Disk) -> String {
    disk.name().to_string_lossy().into_owned()
}

fn describe(disk: &Disk) -> Drive {
    let usage = disk.usage();
    Drive {
        device: device_name(disk),
        read_bytes: usage.total_read_bytes,
        written_bytes: usage.total_written_bytes,
    }
}

/// `sysinfo` reports zeros for a device without counters, such as an overlay. Mounting a real
/// device already reads from it.
fn is_known(drive: &Drive) -> bool {
    drive.read_bytes > 0 || drive.written_bytes > 0
}
