use crate::snapshot::{AgentUsage, Cpu, Filesystem, Memory, Network, Snapshot};

#[cfg(test)]
mod tests;

const UNITS: [&str; 5] = ["KiB", "MiB", "GiB", "TiB", "PiB"];
const UNIT_STEP: f64 = 1024.0;

/// Renders a snapshot for people.
pub fn render(snapshot: &Snapshot) -> String {
    let mut lines = vec![cpu_line(&snapshot.cpu)];
    lines.extend(memory_lines(&snapshot.memory));
    lines.extend(filesystem_lines(&snapshot.filesystems));
    lines.extend(network_lines(&snapshot.networks));
    lines.extend(snapshot.agent.as_ref().map(agent_line));
    lines.join("\n") + "\n"
}

fn cpu_line(cpu: &Cpu) -> String {
    format!("CPU      {:.1}% busy on {} logical CPUs", cpu.average_ratio * 100.0, cpu.core_ratios.len())
}

fn memory_lines(memory: &Memory) -> [String; 2] {
    let swap = match memory.swap_total_bytes {
        0 => "none".to_owned(),
        total => available_of(memory.swap_free_bytes, total),
    };
    [
        format!("Memory   {}", available_of(memory.available_bytes, memory.total_bytes)),
        format!("Swap     {swap}"),
    ]
}

fn available_of(available: u64, total: u64) -> String {
    format!("{} available of {}", format_bytes(available), format_bytes(total))
}

fn filesystem_lines(filesystems: &[Filesystem]) -> Vec<String> {
    let rows = filesystems.iter().map(|filesystem| {
        let space = available_of(filesystem.available_bytes, filesystem.size_bytes);
        format!("  {}  {space} ({})", printable(&filesystem.mountpoint), printable(&filesystem.fstype))
    });
    section("Disks", rows)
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

fn format_bytes(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut unit = "B";
    for larger_unit in UNITS {
        if value < UNIT_STEP {
            break;
        }
        value /= UNIT_STEP;
        unit = larger_unit;
    }
    if unit == "B" { format!("{bytes} B") } else { format!("{value:.1} {unit}") }
}

/// Volume names come from whoever formatted the disk, so control characters must not reach the
/// terminal.
fn printable(name: &str) -> String {
    name.chars()
        .map(|character| if character.is_control() { char::REPLACEMENT_CHARACTER } else { character })
        .collect()
}
