use std::cmp::Ordering;

use crate::snapshot::Process;

#[cfg(test)]
mod tests;

const MAX_QUERY_CHARACTERS: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Column {
    Name,
    Pid,
    Cpu,
    Memory,
    Running,
}

impl Column {
    pub const ALL: [Self; 5] = [Self::Name, Self::Pid, Self::Cpu, Self::Memory, Self::Running];

    pub fn title(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Pid => "PID",
            Self::Cpu => "CPU",
            Self::Memory => "Memory",
            Self::Running => "Running for",
        }
    }

    /// Text is looked up from A, numbers from the largest.
    fn natural_direction(self) -> Direction {
        match self {
            Self::Name | Self::Pid => Direction::Ascending,
            Self::Cpu | Self::Memory | Self::Running => Direction::Descending,
        }
    }

    fn compare(self, a: &Process, b: &Process) -> Ordering {
        match self {
            Self::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            Self::Pid => a.pid.cmp(&b.pid),
            Self::Cpu => a.cpu_ratio.total_cmp(&b.cpu_ratio),
            Self::Memory => a.resident_bytes.cmp(&b.resident_bytes),
            Self::Running => a.running_seconds.cmp(&b.running_seconds),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    Ascending,
    Descending,
}

impl Direction {
    fn reversed(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }
}

/// How the full list is searched and ordered.
pub struct ProcessList {
    query: String,
    column: Column,
    direction: Direction,
}

impl Default for ProcessList {
    fn default() -> Self {
        Self { query: String::new(), column: Column::Cpu, direction: Direction::Descending }
    }
}

impl ProcessList {
    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn type_text(&mut self, text: &str) {
        let room = MAX_QUERY_CHARACTERS.saturating_sub(self.query.chars().count());
        self.query.extend(text.chars().filter(|character| !character.is_control()).take(room));
    }

    pub fn erase_last(&mut self) {
        self.query.pop();
    }

    pub fn clear_query(&mut self) {
        self.query.clear();
    }

    /// Nothing for columns the list is not ordered by.
    pub fn direction_of(&self, column: Column) -> Option<Direction> {
        (self.column == column).then_some(self.direction)
    }

    /// Choosing a column again turns the order around.
    pub fn order_by(&mut self, column: Column) {
        self.direction =
            if self.column == column { self.direction.reversed() } else { column.natural_direction() };
        self.column = column;
    }

    /// Finds processes by a part of their name or by their exact PID.
    pub fn select(&self, processes: &[Process]) -> Vec<Process> {
        let wanted = self.query.trim().to_lowercase();
        let matches = |process: &&Process| {
            process.name.to_lowercase().contains(&wanted) || process.pid.to_string() == wanted
        };
        let mut selected: Vec<Process> = processes.iter().filter(matches).cloned().collect();
        selected.sort_by(|a, b| {
            let ascending = self.column.compare(a, b);
            let ordered = match self.direction {
                Direction::Ascending => ascending,
                Direction::Descending => ascending.reverse(),
            };
            // Equal rows must not trade places every second.
            ordered.then(a.pid.cmp(&b.pid))
        });
        selected
    }
}
