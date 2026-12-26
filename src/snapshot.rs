#[cfg(test)]
pub mod fixture;

/// Everything measured in one collection.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    /// Missing when the operating system does not report it.
    pub load: Option<LoadAverage>,
    pub uptime_seconds: Option<u64>,
    pub cpu: Cpu,
    pub memory: Memory,
    pub filesystems: Vec<Filesystem>,
    pub drives: Vec<Drive>,
    pub networks: Vec<Network>,
    /// Empty when the machine has no readable sensors, as is usual for virtual ones.
    pub temperatures: Vec<Temperature>,
    /// Missing on machines without a battery.
    pub battery: Option<Battery>,
    /// Missing when the operating system refuses to describe the agent's own process.
    pub agent: Option<AgentUsage>,
    /// Every process, or `None` when the collector was not asked for them.
    pub processes: Option<Vec<Process>>,
    pub collection: Collection,
}

/// Average number of runnable processes over the last 1, 5 and 15 minutes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoadAverage {
    pub one_minute: f64,
    pub five_minutes: f64,
    pub fifteen_minutes: f64,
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
    /// Missing when the operating system does not report it.
    pub pressure: Option<MemoryPressure>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MemoryPressure {
    Normal,
    /// Programs are slowed down by a lack of memory.
    Warning,
    /// Programs are mostly waiting for memory.
    #[cfg_attr(windows, expect(dead_code, reason = "Windows does not report this level"))]
    Critical,
}

impl MemoryPressure {
    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Warning => "warning",
            Self::Critical => "critical",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Temperature {
    pub sensor: String,
    pub celsius: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Battery {
    /// Between 0 and 1.
    pub charge_ratio: f64,
    pub state: BatteryState,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BatteryState {
    Charging,
    Discharging,
    /// Connected to power without charging, for example because it is full.
    Idle,
}

impl BatteryState {
    pub fn name(self) -> &'static str {
        match self {
            Self::Charging => "charging",
            Self::Discharging => "discharging",
            Self::Idle => "idle",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Filesystem {
    pub device: String,
    pub mountpoint: String,
    pub fstype: String,
    pub size_bytes: u64,
    pub available_bytes: u64,
}

/// Totals since the machine started.
#[derive(Debug, Clone, PartialEq)]
pub struct Drive {
    pub device: String,
    pub read_bytes: u64,
    pub written_bytes: u64,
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

/// Command lines are left out on purpose, because they can contain passwords.
#[derive(Debug, Clone, PartialEq)]
pub struct Process {
    pub pid: u32,
    pub name: String,
    /// 1 means one fully used logical CPU.
    pub cpu_ratio: f64,
    pub resident_bytes: u64,
    /// Unknown on macOS for a process of another user, whose usage is reported as zero.
    pub running_seconds: Option<u64>,
}
