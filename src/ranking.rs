use crate::snapshot::Process;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProcessOrder {
    Cpu,
    Memory,
}

pub struct TopProcesses {
    pub by_cpu: Vec<Process>,
    pub by_memory: Vec<Process>,
}

impl TopProcesses {
    pub fn new(processes: &[Process], count: usize) -> Self {
        Self {
            by_cpu: top(processes, ProcessOrder::Cpu, count),
            by_memory: top(processes, ProcessOrder::Memory, count),
        }
    }
}

/// The heaviest processes first. Equal ones are ordered by PID so that rows do not jump around.
pub fn top(processes: &[Process], order: ProcessOrder, count: usize) -> Vec<Process> {
    let mut ranked: Vec<&Process> = processes.iter().collect();
    ranked.sort_by(|a, b| {
        let heavier_first = match order {
            ProcessOrder::Cpu => b.cpu_ratio.total_cmp(&a.cpu_ratio),
            ProcessOrder::Memory => b.resident_bytes.cmp(&a.resident_bytes),
        };
        heavier_first.then(a.pid.cmp(&b.pid))
    });
    ranked.into_iter().take(count).cloned().collect()
}
