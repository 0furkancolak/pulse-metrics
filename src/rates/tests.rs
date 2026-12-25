use super::*;
use crate::snapshot::fixture::sample_snapshot;

/// The sample two seconds later, after moving the given bytes.
fn later_snapshot(read: u64, received: u64) -> Snapshot {
    let mut snapshot = sample_snapshot();
    snapshot.collection.finished_at_unix_seconds += 2.0;
    snapshot.drives[0].read_bytes += read;
    snapshot.networks[0].received.bytes += received;
    snapshot
}

#[test]
fn rates_are_bytes_per_second() {
    let rates = Rates::between(&sample_snapshot(), &later_snapshot(2000, 500)).unwrap();
    assert_eq!(rates.disk, Flow { incoming: 1000.0, outgoing: 0.0 });
    assert_eq!(rates.network, Flow { incoming: 250.0, outgoing: 0.0 });
}

#[test]
fn loopback_and_new_devices_are_ignored() {
    let mut later = later_snapshot(0, 0);
    for name in ["lo", "usb0"] {
        let mut network = later.networks[0].clone();
        network.interface = name.into();
        later.networks.push(network);
    }
    let mut earlier = sample_snapshot();
    earlier.networks.push(Network { interface: "lo".into(), ..earlier.networks[0].clone() });
    earlier.networks[1].received.bytes = 0;
    assert_eq!(Rates::between(&earlier, &later).unwrap().network, Flow::default());
}

#[test]
fn a_reset_counter_is_not_negative() {
    let rates = Rates::between(&later_snapshot(5000, 0), &{
        let mut reset = later_snapshot(0, 0);
        reset.collection.finished_at_unix_seconds += 1.0;
        reset
    });
    assert_eq!(rates.unwrap().disk.incoming, 0.0);
}

#[test]
fn there_is_no_rate_without_elapsed_time() {
    assert_eq!(Rates::between(&sample_snapshot(), &sample_snapshot()), None);
    assert_eq!(Rates::between(&later_snapshot(0, 0), &sample_snapshot()), None);
}

#[test]
fn devices_are_listed_separately() {
    let rates = Rates::between(&sample_snapshot(), &later_snapshot(2000, 500)).unwrap();
    let flow = Flow { incoming: 1000.0, outgoing: 0.0 };
    assert_eq!(rates.drives, [DeviceFlow { name: "/dev/sda1".into(), flow }]);
    assert_eq!(rates.interfaces[0].name, "eth0");
}

#[test]
fn an_interface_that_never_moved_a_byte_is_not_listed() {
    let with_unused_interface = |mut snapshot: Snapshot| {
        let mut unused = snapshot.networks[0].clone();
        unused.interface = "en4".into();
        unused.received.bytes = 0;
        unused.transmitted.bytes = 0;
        snapshot.networks.push(unused);
        snapshot
    };
    let earlier = with_unused_interface(sample_snapshot());
    let later = with_unused_interface(later_snapshot(0, 0));
    assert_eq!(Rates::between(&earlier, &later).unwrap().interfaces.len(), 1);
}
