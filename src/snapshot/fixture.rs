use super::*;

/// A snapshot with fixed values and awkward names, for tests of the output formats.
pub fn sample_snapshot() -> Snapshot {
    Snapshot {
        cpu: Cpu { average_ratio: 0.375, core_ratios: vec![0.25, 0.5] },
        memory: Memory {
            total_bytes: 16 << 30,
            available_bytes: 4 << 30,
            swap_total_bytes: 2 << 30,
            swap_free_bytes: 1 << 30,
        },
        filesystems: vec![Filesystem {
            device: "/dev/sda1".into(),
            mountpoint: "/mnt/my \"disk\"\n".into(),
            fstype: "ext4".into(),
            size_bytes: 1000,
            available_bytes: 400,
        }],
        networks: vec![Network {
            interface: "eth0".into(),
            received: Traffic { bytes: 2048, packets: 2, errors: 3 },
            transmitted: Traffic { bytes: 4096, packets: 5, errors: 6 },
        }],
        agent: Some(AgentUsage { cpu_seconds: 0.25, resident_bytes: 5 << 20 }),
        collection: Collection {
            completed: 7,
            duration_seconds: 0.0000005,
            finished_at_unix_seconds: 1_700_000_000.5,
        },
    }
}
