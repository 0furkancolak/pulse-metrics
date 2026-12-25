use super::*;

/// A snapshot with fixed values and awkward names, for tests of the output formats.
pub fn sample_snapshot() -> Snapshot {
    Snapshot {
        load: Some(LoadAverage { one_minute: 0.5, five_minutes: 1.25, fifteen_minutes: 2.0 }),
        uptime_seconds: Some(93_784),
        cpu: Cpu { average_ratio: 0.375, core_ratios: vec![0.25, 0.5] },
        memory: Memory {
            total_bytes: 16 << 30,
            available_bytes: 4 << 30,
            swap_total_bytes: 2 << 30,
            swap_free_bytes: 1 << 30,
            pressure: Some(MemoryPressure::Warning),
        },
        filesystems: vec![Filesystem {
            device: "/dev/sda1".into(),
            mountpoint: "/mnt/my \"disk\"\n".into(),
            fstype: "ext4".into(),
            size_bytes: 1000,
            available_bytes: 400,
        }],
        drives: vec![Drive { device: "/dev/sda1".into(), read_bytes: 3 << 20, written_bytes: 5 << 20 }],
        networks: vec![Network {
            interface: "eth0".into(),
            received: Traffic { bytes: 2048, packets: 2, errors: 3 },
            transmitted: Traffic { bytes: 4096, packets: 5, errors: 6 },
        }],
        temperatures: vec![Temperature { sensor: "cpu".into(), celsius: 61.5 }],
        battery: Some(Battery { charge_ratio: 0.8, state: BatteryState::Discharging }),
        agent: Some(AgentUsage { cpu_seconds: 0.25, resident_bytes: 5 << 20 }),
        processes: Some(vec![
            process(10, "small", 0.0, 1 << 20),
            process(20, "busy", 1.5, 2 << 20),
            process(30, "large", 0.25, 1 << 30),
        ]),
        collection: Collection {
            completed: 7,
            duration_seconds: 0.0000005,
            finished_at_unix_seconds: 1_700_000_000.5,
        },
    }
}

fn process(pid: u32, name: &str, cpu_ratio: f64, resident_bytes: u64) -> Process {
    Process { pid, name: name.into(), cpu_ratio, resident_bytes, running_seconds: Some(60) }
}
