use std::collections::VecDeque;

use crate::alerts::{self, Alert, NewAlerts, SustainedCpu, Thresholds};
use crate::ranking::{self, ProcessOrder};
use crate::rates::Rates;
use crate::snapshot::{Process, Snapshot};

/// As many as a very wide terminal has columns.
const MAX_CPU_HISTORY: usize = 500;
const DEFAULT_PROCESS_COUNT: usize = 50;

/// What the live view shows, apart from how it looks.
pub struct Session {
    pub process_order: ProcessOrder,
    pub latest: Option<Snapshot>,
    pub rates: Option<Rates>,
    /// Percentages, the newest first.
    pub cpu_history: VecDeque<u64>,
    pub alerts: Vec<Alert>,
    process_count: usize,
    thresholds: Thresholds,
    sustained_cpu: SustainedCpu,
    new_alerts: NewAlerts,
}

impl Session {
    pub fn new(process_count: Option<usize>, thresholds: Thresholds) -> Self {
        Self {
            process_order: ProcessOrder::Cpu,
            latest: None,
            rates: None,
            cpu_history: VecDeque::new(),
            alerts: Vec::new(),
            process_count: process_count.unwrap_or(DEFAULT_PROCESS_COUNT),
            thresholds,
            sustained_cpu: SustainedCpu::default(),
            new_alerts: NewAlerts::default(),
        }
    }

    /// Returns the alerts that just started.
    pub fn record(&mut self, snapshot: Snapshot) -> Vec<Alert> {
        let now = snapshot.collection.finished_at_unix_seconds;
        let cpu = self.sustained_cpu.add(now, snapshot.cpu.average_ratio);
        self.alerts = alerts::check(&self.thresholds, &snapshot, cpu);
        self.rates = self.latest.as_ref().and_then(|earlier| Rates::between(earlier, &snapshot));
        self.cpu_history.push_front((snapshot.cpu.average_ratio * 100.0).round() as u64);
        self.cpu_history.truncate(MAX_CPU_HISTORY);
        self.latest = Some(snapshot);
        self.new_alerts.pick(&self.alerts, now)
    }

    pub fn top_processes(&self) -> Vec<Process> {
        let processes = self.latest.as_ref().and_then(|snapshot| snapshot.processes.as_deref());
        ranking::top(processes.unwrap_or_default(), self.process_order, self.process_count)
    }
}
