use super::*;
use crate::snapshot::fixture::sample_snapshot;

fn top_pids(processes: &[Process], order: ProcessOrder, count: usize) -> Vec<u32> {
    top(processes, order, count).iter().map(|process| process.pid).collect()
}

#[test]
fn heaviest_processes_come_first() {
    let processes = sample_snapshot().processes.unwrap();
    assert_eq!(top_pids(&processes, ProcessOrder::Cpu, 2), [20, 30]);
    assert_eq!(top_pids(&processes, ProcessOrder::Memory, 9), [30, 20, 10]);
}

#[test]
fn equal_processes_keep_a_stable_order() {
    let mut processes = sample_snapshot().processes.unwrap();
    processes.reverse();
    for process in &mut processes {
        process.cpu_ratio = 0.0;
    }
    assert_eq!(top_pids(&processes, ProcessOrder::Cpu, 3), [10, 20, 30]);
}
