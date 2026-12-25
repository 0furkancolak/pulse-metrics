//! Writes the visible time as CSV or JSON.

use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use super::files;
use super::history::Sample;
use crate::json::Value;

#[cfg(test)]
mod tests;

const MAX_NAME_ATTEMPTS: u32 = 1000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Format {
    Csv,
    Json,
}

impl Format {
    fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Json => "json",
        }
    }
}

type Field = (&'static str, fn(&Sample) -> Option<f64>);

const FIELDS: [Field; 13] = [
    ("unix_seconds", |sample| Some(sample.unix_seconds)),
    ("cpu_ratio", |sample| Some(sample.cpu_ratio)),
    ("memory_used_bytes", |sample| Some(sample.memory_used_bytes as f64)),
    ("swap_used_bytes", |sample| Some(sample.swap_used_bytes as f64)),
    ("load1", |sample| Some(sample.load?.one_minute)),
    ("load5", |sample| Some(sample.load?.five_minutes)),
    ("load15", |sample| Some(sample.load?.fifteen_minutes)),
    ("hottest_celsius", |sample| sample.hottest_celsius),
    ("battery_ratio", |sample| sample.battery_ratio),
    ("disk_read_bytes_per_second", |sample| Some(sample.rates.as_ref()?.disk.incoming)),
    ("disk_written_bytes_per_second", |sample| Some(sample.rates.as_ref()?.disk.outgoing)),
    ("network_received_bytes_per_second", |sample| Some(sample.rates.as_ref()?.network.incoming)),
    ("network_sent_bytes_per_second", |sample| Some(sample.rates.as_ref()?.network.outgoing)),
];

/// Returns the path of the new file.
pub fn save(samples: &[Sample], format: Format, folder: &Path) -> io::Result<PathBuf> {
    let content = match format {
        Format::Csv => to_csv(samples),
        Format::Json => to_json(samples),
    };
    let moment = samples.last().map_or(0.0, |sample| sample.unix_seconds) as u64;
    for attempt in 0..MAX_NAME_ATTEMPTS {
        let suffix = if attempt == 0 { String::new() } else { format!("-{attempt}") };
        let path = folder.join(format!("pulse-metrics-{moment}{suffix}.{}", format.extension()));
        match files::create_new(&path) {
            Ok(mut file) => return file.write_all(content.as_bytes()).map(|()| path),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(ErrorKind::AlreadyExists.into())
}

/// Cores have a column each, after everything else.
fn to_csv(samples: &[Sample]) -> String {
    let core_count = samples.iter().map(|sample| sample.core_ratios.len()).max().unwrap_or(0);
    let names = FIELDS.iter().map(|(name, _)| (*name).to_owned());
    let heading = names.chain((0..core_count).map(|core| format!("core{core}_ratio")));
    let row = |sample: &Sample| {
        let fields = FIELDS.iter().map(|(_, value)| value(sample));
        let cores = (0..core_count).map(|core| sample.core_ratios.get(core).copied());
        let cells = fields.chain(cores).map(|value| value.map_or(String::new(), |value| value.to_string()));
        cells.collect::<Vec<_>>().join(",")
    };
    let rows = samples.iter().map(row);
    std::iter::once(heading.collect::<Vec<_>>().join(",")).chain(rows).map(|line| line + "\n").collect()
}

fn to_json(samples: &[Sample]) -> String {
    let object = |sample: &Sample| {
        let mut fields: Vec<(&'static str, Value)> =
            FIELDS.iter().map(|(name, value)| (*name, value(sample).into())).collect();
        let cores = sample.core_ratios.iter().map(|ratio| (*ratio).into()).collect();
        fields.push(("core_ratios", Value::List(cores)));
        Value::Object(fields)
    };
    format!("{}\n", Value::List(samples.iter().map(object).collect()))
}
