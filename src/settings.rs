//! The settings file: one `name = value` per line, `#` starts a comment.

use std::fmt;
use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::path::Path;

use crate::alerts::Thresholds;
use crate::paths;

#[cfg(test)]
mod tests;

const MAX_FILE_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Switch {
    On,
    #[default]
    Off,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    pub thresholds: Thresholds,
    pub notifications: Switch,
    #[cfg(feature = "gui")]
    pub keep_history: Switch,
}

#[derive(Debug, PartialEq)]
pub struct Problem {
    line: usize,
    reason: Reason,
}

#[derive(Debug, PartialEq)]
enum Reason {
    NotAnAssignment,
    UnknownName(String),
    NotAPercentage(String),
    NotATemperature(String),
    NotASwitch(String),
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: ", self.line)?;
        match &self.reason {
            Reason::NotAnAssignment => write!(f, "expected `name = value`"),
            Reason::UnknownName(name) => write!(f, "unknown setting {name:?}"),
            Reason::NotAPercentage(value) => write!(f, "expected a percentage from 1 to 100, got {value:?}"),
            Reason::NotATemperature(value) => {
                write!(f, "expected degrees Celsius from 1 to 150, got {value:?}")
            }
            Reason::NotASwitch(value) => write!(f, "expected on or off, got {value:?}"),
        }
    }
}

/// Without a settings file nothing is set.
pub fn load() -> io::Result<Settings> {
    match paths::settings_file() {
        Some(path) => load_from(&path),
        None => Ok(Settings::default()),
    }
}

fn load_from(path: &Path) -> io::Result<Settings> {
    let text = match read_bounded(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Settings::default()),
        Err(error) => return Err(describe(path, &error)),
    };
    parse(&text).map_err(|problem| describe(path, &problem))
}

fn describe(path: &Path, problem: &impl fmt::Display) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, format!("settings file {}: {problem}", path.display()))
}

fn read_bounded(path: &Path) -> io::Result<String> {
    let mut text = String::new();
    let length = File::open(path)?.take(MAX_FILE_BYTES + 1).read_to_string(&mut text)?;
    if length as u64 > MAX_FILE_BYTES {
        return Err(ErrorKind::FileTooLarge.into());
    }
    Ok(text)
}

fn parse(text: &str) -> Result<Settings, Problem> {
    let mut settings = Settings::default();
    for (index, line) in text.lines().enumerate() {
        let content = line.split('#').next().unwrap_or_default().trim();
        if !content.is_empty() {
            apply(&mut settings, content).map_err(|reason| Problem { line: index + 1, reason })?;
        }
    }
    Ok(settings)
}

fn apply(settings: &mut Settings, assignment: &str) -> Result<(), Reason> {
    let (name, value) = assignment.split_once('=').ok_or(Reason::NotAnAssignment)?;
    let (name, value) = (name.trim(), value.trim());
    let thresholds = &mut settings.thresholds;
    match name {
        "cpu_percent" => thresholds.cpu_ratio = Some(ratio(value)?),
        "memory_percent" => thresholds.memory_ratio = Some(ratio(value)?),
        "swap_percent" => thresholds.swap_ratio = Some(ratio(value)?),
        "disk_percent" => thresholds.disk_ratio = Some(ratio(value)?),
        "battery_percent" => thresholds.battery_ratio = Some(ratio(value)?),
        "temperature_celsius" => thresholds.temperature_celsius = Some(celsius(value)?),
        "notifications" => settings.notifications = switch(value)?,
        "keep_history" => {
            let _chosen = switch(value)?;
            #[cfg(feature = "gui")]
            {
                settings.keep_history = _chosen;
            }
        }
        _ => return Err(Reason::UnknownName(name.to_owned())),
    }
    Ok(())
}

fn ratio(value: &str) -> Result<f64, Reason> {
    let percent = value.strip_suffix('%').unwrap_or(value).trim_end().parse::<f64>();
    match percent {
        Ok(percent) if (1.0..=100.0).contains(&percent) => Ok(percent / 100.0),
        _ => Err(Reason::NotAPercentage(value.to_owned())),
    }
}

fn celsius(value: &str) -> Result<f64, Reason> {
    match value.parse::<f64>() {
        Ok(degrees) if (1.0..=150.0).contains(&degrees) => Ok(degrees),
        _ => Err(Reason::NotATemperature(value.to_owned())),
    }
}

fn switch(value: &str) -> Result<Switch, Reason> {
    match value {
        "on" => Ok(Switch::On),
        "off" => Ok(Switch::Off),
        _ => Err(Reason::NotASwitch(value.to_owned())),
    }
}
