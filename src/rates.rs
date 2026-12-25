use crate::snapshot::{Drive, Network, Snapshot};

#[cfg(test)]
mod tests;

/// Traffic of the loopback interface never leaves the machine.
const LOOPBACK_INTERFACES: [&str; 2] = ["lo", "lo0"];

/// Bytes per second.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Flow {
    pub incoming: f64,
    pub outgoing: f64,
}

/// What the machine's drives and network moved between two snapshots.
#[derive(Debug, Clone, PartialEq)]
pub struct Rates {
    /// All drives and all interfaces together.
    pub disk: Flow,
    pub network: Flow,
    pub drives: Vec<DeviceFlow>,
    pub interfaces: Vec<DeviceFlow>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeviceFlow {
    pub name: String,
    pub flow: Flow,
}

impl Rates {
    /// Returns `None` when no time passed, for example because the clock was set back.
    pub fn between(earlier: &Snapshot, later: &Snapshot) -> Option<Self> {
        let seconds = later.collection.finished_at_unix_seconds - earlier.collection.finished_at_unix_seconds;
        if seconds <= 0.0 {
            return None;
        }
        let drives = per_second(&drive_totals(&earlier.drives), &drive_totals(&later.drives), seconds);
        let interfaces =
            per_second(&network_totals(&earlier.networks), &network_totals(&later.networks), seconds);
        Some(Self { disk: sum(&drives), network: sum(&interfaces), drives, interfaces })
    }
}

struct Totals<'a> {
    name: &'a str,
    incoming: u64,
    outgoing: u64,
}

fn drive_totals(drives: &[Drive]) -> Vec<Totals<'_>> {
    drives
        .iter()
        .map(|drive| Totals {
            name: &drive.device,
            incoming: drive.read_bytes,
            outgoing: drive.written_bytes,
        })
        .collect()
}

/// macOS always has a dozen interfaces that never moved a byte. They would fill the screen with zeros.
fn is_worth_showing(network: &Network) -> bool {
    let was_used = network.received.bytes > 0 || network.transmitted.bytes > 0;
    was_used && !LOOPBACK_INTERFACES.contains(&network.interface.as_str())
}

fn network_totals(networks: &[Network]) -> Vec<Totals<'_>> {
    networks
        .iter()
        .filter(|network| is_worth_showing(network))
        .map(|network| Totals {
            name: &network.interface,
            incoming: network.received.bytes,
            outgoing: network.transmitted.bytes,
        })
        .collect()
}

/// A device that just appeared does not count, its total was not moved in this interval. A total
/// that went down was reset and counts as nothing.
fn per_second(earlier: &[Totals], later: &[Totals], seconds: f64) -> Vec<DeviceFlow> {
    let flow_of = |now: &Totals| {
        let before = earlier.iter().find(|before| before.name == now.name)?;
        let flow = Flow {
            incoming: now.incoming.saturating_sub(before.incoming) as f64 / seconds,
            outgoing: now.outgoing.saturating_sub(before.outgoing) as f64 / seconds,
        };
        Some(DeviceFlow { name: now.name.to_owned(), flow })
    };
    later.iter().filter_map(flow_of).collect()
}

fn sum(devices: &[DeviceFlow]) -> Flow {
    devices.iter().fold(Flow::default(), |total, device| Flow {
        incoming: total.incoming + device.flow.incoming,
        outgoing: total.outgoing + device.flow.outgoing,
    })
}
