use crate::ranking::TopProcesses;
use crate::snapshot::{
    AgentUsage, Battery, Cpu, Drive, Filesystem, LoadAverage, Memory, MemoryPressure, Network, Process,
    Snapshot, Temperature,
};
use crate::units::{format_bytes, format_count, format_duration, printable};

#[cfg(test)]
mod tests;

/// Renders a snapshot for people.
pub fn render(snapshot: &Snapshot, top: Option<&TopProcesses>) -> String {
    let mut lines = vec![cpu_line(&snapshot.cpu)];
    lines.extend(snapshot.load.as_ref().map(load_line));
    lines.extend(snapshot.uptime_seconds.map(|seconds| format!("Uptime   {}", format_duration(seconds))));
    lines.extend(memory_lines(&snapshot.memory));
    lines.extend(snapshot.battery.as_ref().map(battery_line));
    lines.extend(temperature_lines(&snapshot.temperatures));
    lines.extend(filesystem_lines(&snapshot.filesystems));
    lines.extend(drive_lines(&snapshot.drives));
    lines.extend(network_lines(&snapshot.networks));
    if let Some(top) = top {
        lines.extend(section("Top processes by CPU", top.by_cpu.iter().map(process_row)));
        lines.extend(section("Top processes by memory", top.by_memory.iter().map(process_row)));
    }
    lines.extend(snapshot.agent.as_ref().map(agent_line));
    lines.join("\n") + "\n"
}

fn cpu_line(cpu: &Cpu) -> String {
    let cores = format_count(cpu.core_ratios.len(), "logical CPU", "logical CPUs");
    format!("CPU      {:.1}% busy on {cores}", cpu.average_ratio * 100.0)
}

fn load_line(load: &LoadAverage) -> String {
    format!(
        "Load     {:.2} {:.2} {:.2} (1, 5, 15 minutes)",
        load.one_minute, load.five_minutes, load.fifteen_minutes
    )
}

fn memory_lines(memory: &Memory) -> Vec<String> {
    let swap = match memory.swap_total_bytes {
        0 => "none".to_owned(),
        total => available_of(memory.swap_free_bytes, total),
    };
    let mut lines = vec![
        format!("Memory   {}", available_of(memory.available_bytes, memory.total_bytes)),
        format!("Swap     {swap}"),
    ];
    lines.extend(memory.pressure.map(pressure_line));
    lines
}

fn available_of(available: u64, total: u64) -> String {
    format!("{} available of {}", format_bytes(available), format_bytes(total))
}

fn pressure_line(pressure: MemoryPressure) -> String {
    format!("Pressure {} (memory)", pressure.name())
}

fn battery_line(battery: &Battery) -> String {
    format!("Battery  {:.0}%, {}", battery.charge_ratio * 100.0, battery.state.name())
}

/// Most virtual machines have no sensors, which is not worth a line.
fn temperature_lines(temperatures: &[Temperature]) -> Vec<String> {
    if temperatures.is_empty() {
        return Vec::new();
    }
    let rows = temperatures
        .iter()
        .map(|temperature| format!("  {}  {:.1} °C", printable(&temperature.sensor), temperature.celsius));
    section("Temperatures", rows)
}

fn filesystem_lines(filesystems: &[Filesystem]) -> Vec<String> {
    let rows = filesystems.iter().map(|filesystem| {
        let space = available_of(filesystem.available_bytes, filesystem.size_bytes);
        format!("  {}  {space} ({})", printable(&filesystem.mountpoint), printable(&filesystem.fstype))
    });
    section("Disks", rows)
}

fn drive_lines(drives: &[Drive]) -> Vec<String> {
    let rows = drives.iter().map(|drive| {
        let (read, written) = (format_bytes(drive.read_bytes), format_bytes(drive.written_bytes));
        format!("  {}  read {read}, written {written}", printable(&drive.device))
    });
    section("Disk activity (totals since the machine started)", rows)
}

fn network_lines(networks: &[Network]) -> Vec<String> {
    let rows = networks.iter().map(|network| {
        format!(
            "  {}  received {}, transmitted {}, errors {}",
            printable(&network.interface),
            format_bytes(network.received.bytes),
            format_bytes(network.transmitted.bytes),
            network.received.errors.saturating_add(network.transmitted.errors)
        )
    });
    section("Network (totals since the interface came up)", rows)
}

/// The name comes last because its length varies.
fn process_row(process: &Process) -> String {
    format!(
        "  {:>7}  {:>6.1}%  {:>10}  {}",
        process.pid,
        process.cpu_ratio * 100.0,
        format_bytes(process.resident_bytes),
        printable(&process.name)
    )
}

fn section(title: &str, rows: impl ExactSizeIterator<Item = String>) -> Vec<String> {
    if rows.len() == 0 {
        return vec![title.to_owned(), "  none found".to_owned()];
    }
    std::iter::once(title.to_owned()).chain(rows).collect()
}

fn agent_line(agent: &AgentUsage) -> String {
    format!(
        "Agent    {:.2} s CPU time, {} resident memory",
        agent.cpu_seconds,
        format_bytes(agent.resident_bytes)
    )
}
