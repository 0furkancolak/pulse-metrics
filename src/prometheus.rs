mod exposition;
#[cfg(test)]
mod tests;

use crate::snapshot::{
    AgentUsage, Collection, Cpu, Drive, Filesystem, LoadAverage, Memory, Network, Snapshot, Temperature,
};
use exposition::{Exposition, Kind, Label};

/// Renders every metric in the Prometheus text exposition format.
pub fn render(snapshot: &Snapshot) -> String {
    let mut out = Exposition::default();
    if let Some(load) = &snapshot.load {
        write_load(&mut out, load);
    }
    if let Some(uptime) = snapshot.uptime_seconds {
        out.gauge("host_uptime_seconds", "Time since the machine started.", uptime);
    }
    write_cpu(&mut out, &snapshot.cpu);
    write_memory(&mut out, &snapshot.memory);
    write_filesystems(&mut out, &snapshot.filesystems);
    write_drives(&mut out, &snapshot.drives);
    write_networks(&mut out, &snapshot.networks);
    write_temperatures(&mut out, &snapshot.temperatures);
    if let Some(battery) = &snapshot.battery {
        out.gauge("host_battery_charge_ratio", "Battery charge, 0 to 1.", battery.charge_ratio);
    }
    if let Some(agent) = &snapshot.agent {
        write_agent(&mut out, agent);
    }
    write_collection(&mut out, &snapshot.collection);
    out.into_text()
}

fn write_load(out: &mut Exposition, load: &LoadAverage) {
    out.gauge("host_load1", "1 minute load average.", load.one_minute);
    out.gauge("host_load5", "5 minute load average.", load.five_minutes);
    out.gauge("host_load15", "15 minute load average.", load.fifteen_minutes);
}

fn write_cpu(out: &mut Exposition, cpu: &Cpu) {
    let samples =
        cpu.core_ratios.iter().enumerate().map(|(index, ratio)| (vec![("cpu", index.to_string())], ratio));
    out.family(
        Kind::Gauge,
        "host_cpu_usage_ratio",
        "Share of time each logical CPU was busy since the previous collection, 0 to 1.",
        samples,
    );
}

fn write_memory(out: &mut Exposition, memory: &Memory) {
    out.gauge("host_memory_total_bytes", "Physical memory size.", memory.total_bytes);
    out.gauge(
        "host_memory_available_bytes",
        "Memory that can be used without swapping.",
        memory.available_bytes,
    );
    out.gauge("host_swap_total_bytes", "Swap space size.", memory.swap_total_bytes);
    out.gauge("host_swap_free_bytes", "Unused swap space.", memory.swap_free_bytes);
}

fn write_filesystems(out: &mut Exposition, filesystems: &[Filesystem]) {
    let samples = |value: fn(&Filesystem) -> u64| {
        filesystems.iter().map(move |filesystem| (filesystem_labels(filesystem), value(filesystem)))
    };
    out.family(
        Kind::Gauge,
        "host_filesystem_size_bytes",
        "Filesystem size.",
        samples(|filesystem| filesystem.size_bytes),
    );
    out.family(
        Kind::Gauge,
        "host_filesystem_available_bytes",
        "Space available to unprivileged users.",
        samples(|filesystem| filesystem.available_bytes),
    );
}

fn filesystem_labels(filesystem: &Filesystem) -> Vec<Label> {
    vec![
        ("device", filesystem.device.clone()),
        ("fstype", filesystem.fstype.clone()),
        ("mountpoint", filesystem.mountpoint.clone()),
    ]
}

fn write_drives(out: &mut Exposition, drives: &[Drive]) {
    let samples = |value: fn(&Drive) -> u64| {
        drives.iter().map(move |drive| (vec![("device", drive.device.clone())], value(drive)))
    };
    out.family(
        Kind::Counter,
        "host_disk_read_bytes_total",
        "Bytes read from the device.",
        samples(|drive| drive.read_bytes),
    );
    out.family(
        Kind::Counter,
        "host_disk_written_bytes_total",
        "Bytes written to the device.",
        samples(|drive| drive.written_bytes),
    );
}

fn write_networks(out: &mut Exposition, networks: &[Network]) {
    let mut write = |name, help, value: fn(&Network) -> u64| {
        let samples =
            networks.iter().map(|network| (vec![("interface", network.interface.clone())], value(network)));
        out.family(Kind::Counter, name, help, samples);
    };
    write("host_network_receive_bytes_total", "Bytes received.", |n| n.received.bytes);
    write("host_network_transmit_bytes_total", "Bytes transmitted.", |n| n.transmitted.bytes);
    write("host_network_receive_packets_total", "Packets received.", |n| n.received.packets);
    write("host_network_transmit_packets_total", "Packets transmitted.", |n| n.transmitted.packets);
    write("host_network_receive_errors_total", "Receive errors.", |n| n.received.errors);
    write("host_network_transmit_errors_total", "Transmit errors.", |n| n.transmitted.errors);
}

fn write_temperatures(out: &mut Exposition, temperatures: &[Temperature]) {
    let samples = temperatures
        .iter()
        .map(|temperature| (vec![("sensor", temperature.sensor.clone())], temperature.celsius));
    out.family(Kind::Gauge, "host_temperature_celsius", "Temperature of the sensor.", samples);
}

fn write_agent(out: &mut Exposition, agent: &AgentUsage) {
    out.counter(
        "process_cpu_seconds_total",
        "User and system CPU time spent by this agent.",
        agent.cpu_seconds,
    );
    out.gauge("process_resident_memory_bytes", "Resident memory of this agent.", agent.resident_bytes);
}

fn write_collection(out: &mut Exposition, collection: &Collection) {
    out.counter("pulse_metrics_collections_total", "Completed collections.", collection.completed);
    out.gauge(
        "pulse_metrics_collection_duration_seconds",
        "Time the last collection took.",
        collection.duration_seconds,
    );
    out.gauge(
        "pulse_metrics_last_collection_timestamp_seconds",
        "Unix time when the last collection finished.",
        collection.finished_at_unix_seconds,
    );
}
