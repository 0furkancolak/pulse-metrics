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
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rates {
    pub disk: Flow,
    pub network: Flow,
}

impl Rates {
    /// Returns `None` when no time passed, for example because the clock was set back.
    pub fn between(earlier: &Snapshot, later: &Snapshot) -> Option<Self> {
        let seconds = later.collection.finished_at_unix_seconds - earlier.collection.finished_at_unix_seconds;
        (seconds > 0.0).then(|| Self {
            disk: per_second(&drive_totals(&earlier.drives), &drive_totals(&later.drives), seconds),
            network: per_second(
                &network_totals(&earlier.networks),
                &network_totals(&later.networks),
                seconds,
            ),
        })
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

fn network_totals(networks: &[Network]) -> Vec<Totals<'_>> {
    networks
        .iter()
        .filter(|network| !LOOPBACK_INTERFACES.contains(&network.interface.as_str()))
        .map(|network| Totals {
            name: &network.interface,
            incoming: network.received.bytes,
            outgoing: network.transmitted.bytes,
        })
        .collect()
}

/// A device that just appeared does not count, its total was not moved in this interval. A total
/// that went down was reset and counts as nothing.
fn per_second(earlier: &[Totals], later: &[Totals], seconds: f64) -> Flow {
    let mut flow = Flow::default();
    for now in later {
        if let Some(before) = earlier.iter().find(|before| before.name == now.name) {
            flow.incoming += now.incoming.saturating_sub(before.incoming) as f64 / seconds;
            flow.outgoing += now.outgoing.saturating_sub(before.outgoing) as f64 / seconds;
        }
    }
    flow
}
