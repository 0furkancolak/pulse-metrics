use std::collections::HashMap;
use std::time::Instant;

use sysinfo::Pid;

use crate::snapshot::Process;

/// A PID can be reused, together with the start time it names one process.
type Identity = (Pid, u64);

/// Works out CPU usage from the CPU time each process had used at two moments. `sysinfo` offers a
/// percentage too, but on Linux it stays zero for a process that was idle until the first moment.
pub struct ProcessMeter {
    cpu_milliseconds: HashMap<Identity, u64>,
    measured_at: Instant,
}

impl ProcessMeter {
    pub fn new(processes: &HashMap<Pid, sysinfo::Process>) -> Self {
        Self { cpu_milliseconds: read_cpu_time(processes), measured_at: Instant::now() }
    }

    /// Describes usage since the previous call.
    pub fn measure(&mut self, processes: &HashMap<Pid, sysinfo::Process>) -> Vec<Process> {
        let earlier = std::mem::replace(self, Self::new(processes));
        let elapsed = (self.measured_at - earlier.measured_at).as_secs_f64();
        let describe = |process: &sysinfo::Process| {
            // A process that is new here started after the previous call.
            let before = earlier.cpu_milliseconds.get(&identity(process)).copied().unwrap_or(0);
            let used = process.accumulated_cpu_time().saturating_sub(before);
            Process {
                pid: process.pid().as_u32(),
                name: process.name().to_string_lossy().into_owned(),
                cpu_ratio: cpu_ratio(used, elapsed),
                resident_bytes: process.memory(),
                running_seconds: has_known_start(process).then(|| process.run_time()),
            }
        };
        processes.values().map(describe).collect()
    }
}

fn read_cpu_time(processes: &HashMap<Pid, sysinfo::Process>) -> HashMap<Identity, u64> {
    processes.values().map(|process| (identity(process), process.accumulated_cpu_time())).collect()
}

/// Counting from 1970 would claim that the process is decades old.
fn has_known_start(process: &sysinfo::Process) -> bool {
    process.start_time() > 0
}

fn identity(process: &sysinfo::Process) -> Identity {
    (process.pid(), process.start_time())
}

pub(super) fn cpu_ratio(cpu_milliseconds: u64, elapsed_seconds: f64) -> f64 {
    if elapsed_seconds <= 0.0 {
        return 0.0;
    }
    cpu_milliseconds as f64 / super::MILLISECONDS_PER_SECOND / elapsed_seconds
}
