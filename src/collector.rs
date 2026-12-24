use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use sysinfo::{
    Disk, DiskRefreshKind, Disks, NetworkData, Networks, Pid, ProcessRefreshKind, ProcessesToUpdate, System,
};

use crate::agent;
use crate::snapshot::{AgentUsage, Collection, Cpu, Filesystem, Memory, Network, Snapshot, Traffic};

#[cfg(test)]
mod tests;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;
/// `sysinfo` returns an empty list, not an error, when it cannot read the Linux mount table.
const NO_FILESYSTEMS_WARNING: &str = "warning: no filesystems found, so disk usage is missing \
    (on Linux, one mount point whose name is not valid UTF-8 hides all of them)";

pub struct Collector {
    system: System,
    disks: Disks,
    networks: Networks,
    own_pid: Option<Pid>,
    missing_filesystems: OngoingProblem,
    completed: u64,
}

impl Collector {
    /// Takes the first CPU reading. The next `collect` reports usage since this moment.
    pub fn new() -> io::Result<Self> {
        let mut system = System::new().map_err(io::Error::other)?;
        system.refresh_cpu_usage();
        Ok(Self {
            system,
            disks: Disks::new().map_err(io::Error::other)?,
            networks: Networks::new().map_err(io::Error::other)?,
            own_pid: sysinfo::get_current_pid().ok(),
            missing_filesystems: OngoingProblem::default(),
            completed: 0,
        })
    }

    pub fn collect(&mut self) -> Snapshot {
        let started = Instant::now();
        let cpu = self.read_cpu();
        let memory = self.read_memory();
        let filesystems = self.read_filesystems();
        let networks = self.read_networks();
        let agent = self.read_own_usage();
        self.completed += 1;

        let collection = Collection {
            completed: self.completed,
            duration_seconds: started.elapsed().as_secs_f64(),
            finished_at_unix_seconds: unix_seconds_now(),
        };
        Snapshot { cpu, memory, filesystems, networks, agent, collection }
    }

    fn read_cpu(&mut self) -> Cpu {
        self.system.refresh_cpu_usage();
        Cpu {
            average_ratio: percent_to_ratio(self.system.global_cpu_usage()),
            core_ratios: self.system.cpus().iter().map(|core| percent_to_ratio(core.usage())).collect(),
        }
    }

    fn read_memory(&mut self) -> Memory {
        self.system.refresh_memory();
        Memory {
            total_bytes: self.system.total_memory(),
            available_bytes: self.system.available_memory(),
            swap_total_bytes: self.system.total_swap(),
            swap_free_bytes: self.system.free_swap(),
        }
    }

    fn read_filesystems(&mut self) -> Vec<Filesystem> {
        self.disks.refresh_specifics(true, DiskRefreshKind::nothing().with_storage());
        let filesystems = unique_by_mountpoint(self.disks.iter().map(describe_disk));
        if self.missing_filesystems.has_just_started(filesystems.is_empty()) {
            agent::log(NO_FILESYSTEMS_WARNING);
        }
        filesystems
    }

    fn read_networks(&mut self) -> Vec<Network> {
        self.networks.refresh(true);
        let mut networks: Vec<Network> =
            self.networks.iter().map(|(name, data)| describe_network(name, data)).collect();
        networks.sort_by(|a, b| a.interface.cmp(&b.interface));
        networks
    }

    fn read_own_usage(&mut self) -> Option<AgentUsage> {
        let pid = self.own_pid?;
        let wanted = ProcessRefreshKind::nothing().with_cpu().with_memory().without_tasks();
        self.system.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, wanted);
        self.system.process(pid).map(|process| AgentUsage {
            cpu_seconds: process.accumulated_cpu_time() as f64 / MILLISECONDS_PER_SECOND,
            resident_bytes: process.memory(),
        })
    }
}

/// Lets a lasting problem be reported once instead of at every collection.
#[derive(Default)]
struct OngoingProblem {
    present: bool,
}

impl OngoingProblem {
    fn has_just_started(&mut self, present_now: bool) -> bool {
        let present_before = std::mem::replace(&mut self.present, present_now);
        present_now && !present_before
    }
}

fn percent_to_ratio(percent: f32) -> f64 {
    (f64::from(percent) / 100.0).clamp(0.0, 1.0)
}

fn describe_disk(disk: &Disk) -> Filesystem {
    Filesystem {
        device: disk.name().to_string_lossy().into_owned(),
        mountpoint: disk.mount_point().to_string_lossy().into_owned(),
        fstype: disk.file_system().to_string_lossy().into_owned(),
        size_bytes: disk.total_space(),
        available_bytes: disk.available_space(),
    }
}

/// Drops filesystems without storage and keeps only the top mount of each mountpoint, because
/// Prometheus rejects a scrape that repeats a series.
fn unique_by_mountpoint(filesystems: impl Iterator<Item = Filesystem>) -> Vec<Filesystem> {
    let by_mountpoint: BTreeMap<String, Filesystem> = filesystems
        .filter(|filesystem| filesystem.size_bytes > 0)
        .map(|filesystem| (filesystem.mountpoint.clone(), filesystem))
        .collect();
    by_mountpoint.into_values().collect()
}

fn describe_network(name: &OsStr, data: &NetworkData) -> Network {
    Network {
        interface: name.to_string_lossy().into_owned(),
        received: Traffic {
            bytes: data.total_received(),
            packets: data.total_packets_received(),
            errors: data.total_errors_on_received(),
        },
        transmitted: Traffic {
            bytes: data.total_transmitted(),
            packets: data.total_packets_transmitted(),
            errors: data.total_errors_on_transmitted(),
        },
    }
}

fn unix_seconds_now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |elapsed| elapsed.as_secs_f64())
}
