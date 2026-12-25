//! Keeps the last hour on disk, so that the next start can show it. One line per sample, fields
//! separated by tabs. Process names stay out of it.

use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::files;
use super::history::{FreeSpace, SPAN_SECONDS, Sample};
use crate::rates::{DeviceFlow, Flow, Rates};
use crate::snapshot::LoadAverage;

#[cfg(test)]
mod tests;

/// Twice as much as an hour usually takes. Reaching it drops everything older than an hour.
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_LINE_BYTES: usize = 64 * 1024;
const VERSION: &str = "1";
const MISSING: &str = "-";

pub struct Archive {
    path: PathBuf,
    file: File,
    written_bytes: u64,
}

impl Archive {
    /// Also returns the samples of the last hour before `now`.
    pub fn open(path: PathBuf, now: f64) -> io::Result<(Self, Vec<Sample>)> {
        files::create_parent(&path)?;
        let samples = read_recent(&path, now);
        let archive = Self::rewrite(path, &samples)?;
        Ok((archive, samples))
    }

    fn rewrite(path: PathBuf, samples: &[Sample]) -> io::Result<Self> {
        let content: String = samples.iter().map(encode).collect();
        files::replace(&path, content.as_bytes())?;
        let file = files::open_for_appending(&path)?;
        Ok(Self { path, file, written_bytes: content.len() as u64 })
    }

    pub fn append(&mut self, sample: &Sample) -> io::Result<()> {
        let line = encode(sample);
        if self.written_bytes + line.len() as u64 > MAX_FILE_BYTES {
            self.shrink(sample.unix_seconds)?;
        }
        self.file.write_all(line.as_bytes())?;
        self.written_bytes += line.len() as u64;
        Ok(())
    }

    /// Keeps at most half of the limit, so that this does not happen again right away.
    fn shrink(&mut self, now: f64) -> io::Result<()> {
        let samples = read_recent(&self.path, now);
        let mut kept_bytes = 0;
        let fits = |sample: &&Sample| {
            kept_bytes += encode(sample).len() as u64;
            kept_bytes <= MAX_FILE_BYTES / 2
        };
        let kept = samples.iter().rev().take_while(fits).count();
        *self = Self::rewrite(self.path.clone(), &samples[samples.len() - kept..])?;
        Ok(())
    }
}

/// Damaged lines are skipped, for example the last one after a crash.
fn read_recent(path: &Path, now: f64) -> Vec<Sample> {
    let text = files::read_bounded(path, MAX_FILE_BYTES).unwrap_or_default();
    let is_recent = |sample: &Sample| (now - SPAN_SECONDS..now).contains(&sample.unix_seconds);
    let mut samples: Vec<Sample> = text.lines().filter_map(decode).filter(is_recent).collect();
    // Two windows may have written at the same time.
    samples.sort_by(|a, b| a.unix_seconds.total_cmp(&b.unix_seconds));
    samples.dedup_by(|a, b| a.unix_seconds == b.unix_seconds);
    samples
}

fn encode(sample: &Sample) -> String {
    let load = sample
        .load
        .map(|load| format!("{:.2},{:.2},{:.2}", load.one_minute, load.five_minutes, load.fifteen_minutes));
    let spaces = sample
        .free_space
        .iter()
        .map(|space| format!("{}={}", escape(&space.mountpoint), space.available_bytes));
    let rates = sample.rates.as_ref();
    let fields = [
        VERSION.to_owned(),
        format!("{:.3}", sample.unix_seconds),
        format!("{:.3}", sample.cpu_ratio),
        join(sample.core_ratios.iter().map(|ratio| format!("{ratio:.2}"))),
        sample.memory_used_bytes.to_string(),
        sample.swap_used_bytes.to_string(),
        load.unwrap_or(MISSING.into()),
        optional(sample.hottest_celsius),
        optional(sample.battery_ratio),
        join(spaces),
        rates.map_or(MISSING.into(), |rates| encode_devices(rates.disk, &rates.drives)),
        rates.map_or(MISSING.into(), |rates| encode_devices(rates.network, &rates.interfaces)),
    ];
    fields.join("\t") + "\n"
}

/// The total comes first and has no name.
fn encode_devices(total: Flow, devices: &[DeviceFlow]) -> String {
    let encode =
        |name: &str, flow: Flow| format!("{}={:.0}/{:.0}", escape(name), flow.incoming, flow.outgoing);
    let devices = devices.iter().map(|device| encode(&device.name, device.flow));
    join(std::iter::once(encode("", total)).chain(devices))
}

fn optional(value: Option<f64>) -> String {
    value.map_or(MISSING.into(), |value| format!("{value:.2}"))
}

fn join(items: impl Iterator<Item = String>) -> String {
    items.collect::<Vec<_>>().join(",")
}

fn decode(line: &str) -> Option<Sample> {
    if line.len() > MAX_LINE_BYTES {
        return None;
    }
    let fields: Vec<&str> = line.split('\t').collect();
    let [VERSION, time, cpu, cores, memory, swap, load, celsius, battery, spaces, drives, interfaces] =
        fields[..]
    else {
        return None;
    };
    Some(Sample {
        unix_seconds: number(time)?,
        cpu_ratio: ratio(cpu)?,
        core_ratios: items(cores).map(ratio).collect::<Option<_>>()?,
        memory_used_bytes: memory.parse().ok()?,
        swap_used_bytes: swap.parse().ok()?,
        load: decode_optional(load, decode_load)?,
        hottest_celsius: decode_optional(celsius, number)?,
        battery_ratio: decode_optional(battery, ratio)?,
        free_space: items(spaces).map(decode_space).collect::<Option<_>>()?,
        rates: decode_rates(drives, interfaces)?,
        processes: Vec::new(),
    })
}

/// The outer `None` means damaged, the inner one that nothing was measured.
fn decode_optional<T>(field: &str, decode: impl Fn(&str) -> Option<T>) -> Option<Option<T>> {
    if field == MISSING { Some(None) } else { decode(field).map(Some) }
}

fn decode_load(field: &str) -> Option<LoadAverage> {
    let numbers: Vec<f64> = items(field).map(number).collect::<Option<_>>()?;
    let [one_minute, five_minutes, fifteen_minutes] = numbers[..] else { return None };
    Some(LoadAverage { one_minute, five_minutes, fifteen_minutes })
}

fn decode_space(item: &str) -> Option<FreeSpace> {
    let (mountpoint, available) = item.split_once('=')?;
    Some(FreeSpace { mountpoint: unescape(mountpoint)?, available_bytes: available.parse().ok()? })
}

fn decode_rates(drives: &str, interfaces: &str) -> Option<Option<Rates>> {
    let (Some(drives), Some(interfaces)) =
        (decode_optional(drives, decode_devices)?, decode_optional(interfaces, decode_devices)?)
    else {
        return Some(None);
    };
    let ((disk, drives), (network, interfaces)) = (drives, interfaces);
    Some(Some(Rates { disk, network, drives, interfaces }))
}

fn decode_devices(field: &str) -> Option<(Flow, Vec<DeviceFlow>)> {
    let mut devices = items(field).map(decode_device).collect::<Option<Vec<_>>>()?.into_iter();
    Some((devices.next()?.flow, devices.collect()))
}

fn decode_device(item: &str) -> Option<DeviceFlow> {
    let (name, flow) = item.split_once('=')?;
    let (incoming, outgoing) = flow.split_once('/')?;
    let flow = Flow { incoming: number(incoming)?, outgoing: number(outgoing)? };
    Some(DeviceFlow { name: unescape(name)?, flow })
}

fn items(field: &str) -> impl Iterator<Item = &str> {
    field.split(',').filter(|item| !item.is_empty())
}

fn number(text: &str) -> Option<f64> {
    text.parse().ok().filter(|number: &f64| number.is_finite())
}

fn ratio(text: &str) -> Option<f64> {
    number(text).filter(|ratio| (0.0..=1.0).contains(ratio))
}

/// Names are chosen by others and can contain the characters that separate fields.
fn escape(name: &str) -> String {
    let mut escaped = String::new();
    for character in name.chars() {
        if character.is_control() || matches!(character, '%' | ',' | '=') {
            escaped.push_str(&format!("%{:02x}", u32::from(character)));
        } else {
            escaped.push(character);
        }
    }
    escaped
}

fn unescape(text: &str) -> Option<String> {
    let mut parts = text.split('%');
    let mut name = parts.next()?.to_owned();
    for part in parts {
        let (code, rest) = part.split_at_checked(2)?;
        name.push(char::from(u8::from_str_radix(code, 16).ok()?));
        name.push_str(rest);
    }
    Some(name)
}
