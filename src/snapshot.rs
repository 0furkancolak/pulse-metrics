#[cfg(test)]
pub mod fixture;

/// Everything measured in one collection.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub cpu: Cpu,
    pub memory: Memory,
    pub filesystems: Vec<Filesystem>,
    pub networks: Vec<Network>,
    /// Missing when the operating system refuses to describe the agent's own process.
    pub agent: Option<AgentUsage>,
    pub collection: Collection,
}

/// Ratios are between 0 and 1.
#[derive(Debug, Clone, PartialEq)]
pub struct Cpu {
    pub average_ratio: f64,
    pub core_ratios: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Memory {
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub swap_total_bytes: u64,
    pub swap_free_bytes: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Filesystem {
    pub device: String,
    pub mountpoint: String,
    pub fstype: String,
    pub size_bytes: u64,
    pub available_bytes: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Network {
    pub interface: String,
    pub received: Traffic,
    pub transmitted: Traffic,
}

/// Totals since the interface came up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Traffic {
    pub bytes: u64,
    pub packets: u64,
    pub errors: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AgentUsage {
    pub cpu_seconds: f64,
    pub resident_bytes: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Collection {
    pub completed: u64,
    pub duration_seconds: f64,
    pub finished_at_unix_seconds: f64,
}
