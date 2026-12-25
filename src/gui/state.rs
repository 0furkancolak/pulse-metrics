use std::time::Duration;

use super::forecast::{self, Forecast};
use super::history::{History, Period, SPAN_SECONDS, Sample};
use super::processes::ProcessList;
use crate::alerts::{self, Alert, NewAlerts, SustainedCpu, Thresholds};
use crate::ranking::{self, ProcessOrder};
use crate::rates::{DeviceFlow, Flow, Rates};
use crate::snapshot::{Filesystem, Process, Snapshot};

#[cfg(test)]
mod tests;

pub const COLLECTION_INTERVAL: Duration = Duration::from_secs(1);
const MIN_HEAT_SECONDS: f64 = 2.0;
/// Share of the visible time that one step back or forth moves.
const PAN_STEP: f64 = 0.25;
/// The same for the time cursor.
const CURSOR_STEP: f64 = 1.0 / 60.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimeRange {
    OneMinute,
    FiveMinutes,
    FifteenMinutes,
    OneHour,
}

impl TimeRange {
    pub const ALL: [Self; 4] = [Self::OneMinute, Self::FiveMinutes, Self::FifteenMinutes, Self::OneHour];

    pub fn seconds(self) -> f64 {
        match self {
            Self::OneMinute => 60.0,
            Self::FiveMinutes => 300.0,
            Self::FifteenMinutes => 900.0,
            Self::OneHour => SPAN_SECONDS,
        }
    }

    pub fn shortcut(self) -> &'static str {
        match self {
            Self::OneMinute => "1",
            Self::FiveMinutes => "2",
            Self::FifteenMinutes => "3",
            Self::OneHour => "4",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::OneMinute => "1 min",
            Self::FiveMinutes => "5 min",
            Self::FifteenMinutes => "15 min",
            Self::OneHour => "1 h",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    Back,
    Forward,
}

impl Step {
    fn sign(self) -> f64 {
        match self {
            Self::Back => -1.0,
            Self::Forward => 1.0,
        }
    }
}

/// The two kinds of traffic that can be narrowed down to one device.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Traffic {
    Disk,
    Network,
}

/// Everything the window shows, apart from how it looks.
pub struct Dashboard {
    pub range: TimeRange,
    pub process_order: ProcessOrder,
    pub process_list: ProcessList,
    pub history: History,
    pub alerts: Vec<Alert>,
    thresholds: Thresholds,
    sustained_cpu: SustainedCpu,
    new_alerts: NewAlerts,
    latest: Option<Snapshot>,
    /// The moment at the right edge while looking back. Without it the view follows the present.
    held_at: Option<f64>,
    /// The shared time cursor, from 0 at the oldest edge to 1 at the newest.
    cursor: Option<f64>,
    chosen_drive: Option<String>,
    chosen_interface: Option<String>,
}

impl Dashboard {
    pub fn new() -> Self {
        Self {
            range: TimeRange::OneMinute,
            process_order: ProcessOrder::Cpu,
            process_list: ProcessList::default(),
            history: History::default(),
            alerts: Vec::new(),
            thresholds: Thresholds::default(),
            sustained_cpu: SustainedCpu::default(),
            new_alerts: NewAlerts::default(),
            latest: None,
            held_at: None,
            cursor: None,
            chosen_drive: None,
            chosen_interface: None,
        }
    }

    pub fn set_thresholds(&mut self, thresholds: Thresholds) {
        self.thresholds = thresholds;
    }

    /// Fills the past with samples of an earlier run, before anything is recorded.
    pub fn restore(&mut self, samples: Vec<Sample>) {
        samples.into_iter().for_each(|sample| self.history.push(sample));
    }

    /// Returns the alerts that just started.
    pub fn record(&mut self, snapshot: Snapshot) -> Vec<Alert> {
        let now = snapshot.collection.finished_at_unix_seconds;
        let rates = self.latest.as_ref().and_then(|earlier| Rates::between(earlier, &snapshot));
        self.history.push(Sample::new(&snapshot, rates));
        let cpu = self.sustained_cpu.add(now, snapshot.cpu.average_ratio);
        self.alerts = alerts::check(&self.thresholds, &snapshot, cpu);
        self.latest = Some(snapshot);
        self.release_forgotten_moment();
        self.new_alerts.pick(&self.alerts, now)
    }

    pub fn latest(&self) -> Option<&Snapshot> {
        self.latest.as_ref()
    }

    /// What every chart shows.
    pub fn visible(&self) -> Period {
        let end = self.held_at.unwrap_or_else(|| self.now());
        Period { start: end - self.range.seconds(), end }
    }

    /// Everything that can be looked back at.
    pub fn remembered(&self) -> Period {
        Period { start: self.now() - SPAN_SECONDS, end: self.now() }
    }

    fn now(&self) -> f64 {
        self.history.newest().map_or(0.0, |sample| sample.unix_seconds)
    }

    pub fn is_held(&self) -> bool {
        self.held_at.is_some()
    }

    pub fn toggle_hold(&mut self) {
        self.held_at = if self.is_held() { None } else { Some(self.now()) };
    }

    pub fn follow(&mut self) {
        self.held_at = None;
    }

    pub fn pan(&mut self, step: Step) {
        let target = self.visible().end + step.sign() * PAN_STEP * self.range.seconds();
        match step {
            // While the history is shorter than the view, everything is visible already.
            Step::Back if self.earliest_end() > self.visible().end => {}
            Step::Back | Step::Forward => self.hold_at(target),
        }
    }

    /// Centers the view on a position within the remembered hour, from 0 to 1.
    pub fn look_at(&mut self, position: f64) {
        let remembered = self.remembered();
        let moment = remembered.start + position.clamp(0.0, 1.0) * remembered.seconds();
        self.hold_at(moment + self.range.seconds() / 2.0);
    }

    /// Reaching the present follows it again. The past ends where the history does.
    fn hold_at(&mut self, moment: f64) {
        self.held_at = Some(moment.max(self.earliest_end())).filter(|moment| *moment < self.now());
    }

    fn earliest_end(&self) -> f64 {
        self.history.oldest().map_or(0.0, |oldest| oldest.unix_seconds + self.range.seconds())
    }

    /// Nothing is left to show once a held moment is older than the history.
    fn release_forgotten_moment(&mut self) {
        let oldest = self.history.oldest().map_or(0.0, |oldest| oldest.unix_seconds);
        self.held_at = self.held_at.filter(|moment| (oldest..=self.now()).contains(moment));
    }

    /// Returns whether anything changed.
    pub fn move_cursor(&mut self, position: Option<f64>) -> bool {
        let position = position.map(|position| position.clamp(0.0, 1.0));
        std::mem::replace(&mut self.cursor, position) != position
    }

    pub fn step_cursor(&mut self, step: Step) {
        let position = self.cursor.unwrap_or(1.0) + step.sign() * CURSOR_STEP;
        self.move_cursor(Some(position));
    }

    /// The sample under the time cursor.
    pub fn pointed_sample(&self) -> Option<&Sample> {
        let visible = self.visible();
        let moment = visible.start + self.cursor? * visible.seconds();
        self.history.nearest(moment).filter(|sample| sample.unix_seconds >= visible.start)
    }

    /// The sample whose values are written next to the charts.
    pub fn described_sample(&self) -> Option<&Sample> {
        self.pointed_sample().or_else(|| match self.held_at {
            Some(moment) => self.history.nearest(moment),
            None => self.history.newest(),
        })
    }

    /// Some details are only known for the latest moment and must not be shown for another one.
    pub fn describes_present(&self) -> bool {
        self.described_sample().is_none_or(|sample| sample.unix_seconds == self.now())
    }

    /// Every disk with the space it had at the described moment.
    pub fn described_filesystems(&self) -> Vec<Filesystem> {
        let filesystems = self.latest.as_ref().map_or(&[][..], |snapshot| &snapshot.filesystems);
        let spaces = self.described_sample().map_or(&[][..], |sample| &sample.free_space);
        let at_that_moment = |filesystem: &Filesystem| {
            let space = spaces.iter().find(|space| space.mountpoint == filesystem.mountpoint)?;
            Some(Filesystem { available_bytes: space.available_bytes, ..filesystem.clone() })
        };
        filesystems.iter().filter_map(at_that_moment).collect()
    }

    pub fn described_moment(&self) -> String {
        let age = self.described_sample().map_or(0.0, |sample| self.now() - sample.unix_seconds);
        match age.round() as u64 {
            0 => "now".to_owned(),
            seconds @ 1..60 => format!("{seconds} s ago"),
            seconds => format!("{} min {} s ago", seconds / 60, seconds % 60),
        }
    }

    /// Labels for the start, middle and end of the time axis.
    pub fn time_labels(&self) -> [String; 3] {
        let Period { start, end } = self.visible();
        [start, (start + end) / 2.0, end].map(|moment| format_age(self.now() - moment))
    }

    /// The heaviest processes at the described moment.
    pub fn top_processes(&self, count: usize) -> Vec<Process> {
        let processes = self.described_sample().map_or(&[][..], |sample| &sample.processes);
        ranking::top(processes, self.process_order, count)
    }

    /// Every process of the latest moment that matches the search.
    pub fn listed_processes(&self) -> Vec<Process> {
        let processes = self.latest.as_ref().and_then(|snapshot| snapshot.processes.as_deref());
        self.process_list.select(processes.unwrap_or_default())
    }

    pub fn process(&self, pid: u32) -> Option<&Process> {
        self.latest.as_ref()?.processes.as_ref()?.iter().find(|process| process.pid == pid)
    }

    pub fn chosen_device(&self, traffic: Traffic) -> Option<&str> {
        match traffic {
            Traffic::Disk => self.chosen_drive.as_deref(),
            Traffic::Network => self.chosen_interface.as_deref(),
        }
    }

    pub fn choose_device(&mut self, traffic: Traffic, name: Option<String>) {
        match traffic {
            Traffic::Disk => self.chosen_drive = name,
            Traffic::Network => self.chosen_interface = name,
        }
    }

    /// All together comes after the last one.
    pub fn choose_next_device(&mut self, traffic: Traffic) {
        let devices = self.devices(traffic);
        let current = self.chosen_device(traffic);
        let position = current.and_then(|name| devices.iter().position(|device| device == name));
        let next = position.map_or(0, |index| index + 1);
        self.choose_device(traffic, devices.get(next).cloned());
    }

    pub fn fill_forecast(&self, mountpoint: &str) -> Option<Forecast> {
        forecast::fill_time(self.history.within(self.remembered()), mountpoint)
    }

    pub fn devices(&self, traffic: Traffic) -> Vec<String> {
        let rates = self.history.newest().and_then(|sample| sample.rates.as_ref());
        let devices = rates.map_or(&[][..], |rates| devices_of(rates, traffic));
        devices.iter().map(|device| device.name.clone()).collect()
    }

    /// The traffic of the chosen device, or of all together.
    pub fn flow(&self, traffic: Traffic, sample: &Sample) -> Option<Flow> {
        let rates = sample.rates.as_ref()?;
        match (self.chosen_device(traffic), traffic) {
            (Some(name), _) => {
                devices_of(rates, traffic).iter().find(|device| device.name == name).map(|device| device.flow)
            }
            (None, Traffic::Disk) => Some(rates.disk),
            (None, Traffic::Network) => Some(rates.network),
        }
    }

    /// Average usage per core and stretch of time, the oldest first. Empty where nothing was
    /// measured.
    pub fn core_heat(&self, max_columns: usize) -> Vec<Vec<Option<f64>>> {
        // Narrower columns would sometimes fall between two samples.
        let columns = max_columns.min((self.range.seconds() / MIN_HEAT_SECONDS) as usize);
        let cores = self.described_sample().map_or(0, |sample| sample.core_ratios.len());
        let mut sums = vec![vec![(0.0, 0_u32); columns]; cores];
        let visible = self.visible();
        for sample in self.history.within(visible) {
            let across = (sample.unix_seconds - visible.start) / visible.seconds();
            let column = ((across * columns as f64) as usize).min(columns.saturating_sub(1));
            for (row, ratio) in sums.iter_mut().zip(&sample.core_ratios) {
                if let Some((sum, count)) = row.get_mut(column) {
                    *sum += ratio;
                    *count += 1;
                }
            }
        }
        let average = |(sum, count): (f64, u32)| (count > 0).then(|| sum / f64::from(count));
        sums.into_iter().map(|row| row.into_iter().map(average).collect()).collect()
    }

    pub fn statistics(&self, value: impl Fn(&Sample) -> Option<f64>) -> Option<Statistics> {
        let values: Vec<f64> = self.history.within(self.visible()).filter_map(value).collect();
        let lowest = values.iter().copied().reduce(f64::min)?;
        let highest = values.iter().copied().reduce(f64::max)?;
        Some(Statistics { lowest, average: values.iter().sum::<f64>() / values.len() as f64, highest })
    }
}

/// Of the visible time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Statistics {
    pub lowest: f64,
    pub average: f64,
    pub highest: f64,
}

fn devices_of(rates: &Rates, traffic: Traffic) -> &[DeviceFlow] {
    match traffic {
        Traffic::Disk => &rates.drives,
        Traffic::Network => &rates.interfaces,
    }
}

fn format_age(seconds: f64) -> String {
    match seconds.round() as u64 {
        0 => "now".to_owned(),
        seconds @ 1..60 => format!("{seconds} s ago"),
        seconds if seconds % 60 == 0 => format!("{} min ago", seconds / 60),
        seconds => format!("{}:{:02} min ago", seconds / 60, seconds % 60),
    }
}
