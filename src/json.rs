use crate::ranking::TopProcesses;
use crate::snapshot::{
    Battery, Cpu, Drive, Filesystem, LoadAverage, Memory, Network, Process, Snapshot, Temperature, Traffic,
};
pub use value::Value;

#[cfg(test)]
mod tests;
mod value;

/// Renders a snapshot as one JSON object. Values the system does not report are `null`.
pub fn render(snapshot: &Snapshot, top: Option<&TopProcesses>) -> String {
    let mut fields = vec![
        ("collected_at_unix_seconds", snapshot.collection.finished_at_unix_seconds.into()),
        ("uptime_seconds", snapshot.uptime_seconds.into()),
        ("load_average", snapshot.load.as_ref().map(load).into()),
        ("cpu", cpu(&snapshot.cpu)),
        ("memory", memory(&snapshot.memory)),
        ("filesystems", list(&snapshot.filesystems, filesystem)),
        ("disk_activity", list(&snapshot.drives, drive)),
        ("networks", list(&snapshot.networks, network)),
        ("temperatures", list(&snapshot.temperatures, temperature)),
        ("battery", snapshot.battery.as_ref().map(battery).into()),
    ];
    if let Some(top) = top {
        let processes = Value::Object(vec![
            ("by_cpu", list(&top.by_cpu, process)),
            ("by_memory", list(&top.by_memory, process)),
        ]);
        fields.push(("top_processes", processes));
    }
    format!("{}\n", Value::Object(fields))
}

fn list<T>(items: &[T], describe: fn(&T) -> Value) -> Value {
    Value::List(items.iter().map(describe).collect())
}

fn load(load: &LoadAverage) -> Value {
    Value::Object(vec![
        ("one_minute", load.one_minute.into()),
        ("five_minutes", load.five_minutes.into()),
        ("fifteen_minutes", load.fifteen_minutes.into()),
    ])
}

fn cpu(cpu: &Cpu) -> Value {
    Value::Object(vec![
        ("average_usage_ratio", cpu.average_ratio.into()),
        ("core_usage_ratios", list(&cpu.core_ratios, |ratio| (*ratio).into())),
    ])
}

fn memory(memory: &Memory) -> Value {
    Value::Object(vec![
        ("total_bytes", memory.total_bytes.into()),
        ("available_bytes", memory.available_bytes.into()),
        ("swap_total_bytes", memory.swap_total_bytes.into()),
        ("swap_free_bytes", memory.swap_free_bytes.into()),
        ("pressure", memory.pressure.map(|pressure| pressure.name()).into()),
    ])
}

fn filesystem(filesystem: &Filesystem) -> Value {
    Value::Object(vec![
        ("device", filesystem.device.as_str().into()),
        ("mountpoint", filesystem.mountpoint.as_str().into()),
        ("fstype", filesystem.fstype.as_str().into()),
        ("size_bytes", filesystem.size_bytes.into()),
        ("available_bytes", filesystem.available_bytes.into()),
    ])
}

fn drive(drive: &Drive) -> Value {
    Value::Object(vec![
        ("device", drive.device.as_str().into()),
        ("read_bytes_total", drive.read_bytes.into()),
        ("written_bytes_total", drive.written_bytes.into()),
    ])
}

fn network(network: &Network) -> Value {
    Value::Object(vec![
        ("interface", network.interface.as_str().into()),
        ("received", traffic(&network.received)),
        ("transmitted", traffic(&network.transmitted)),
    ])
}

fn temperature(temperature: &Temperature) -> Value {
    Value::Object(vec![
        ("sensor", temperature.sensor.as_str().into()),
        ("celsius", temperature.celsius.into()),
    ])
}

fn battery(battery: &Battery) -> Value {
    Value::Object(vec![("charge_ratio", battery.charge_ratio.into()), ("state", battery.state.name().into())])
}

fn traffic(traffic: &Traffic) -> Value {
    Value::Object(vec![
        ("bytes_total", traffic.bytes.into()),
        ("packets_total", traffic.packets.into()),
        ("errors_total", traffic.errors.into()),
    ])
}

fn process(process: &Process) -> Value {
    Value::Object(vec![
        ("pid", u64::from(process.pid).into()),
        ("name", process.name.as_str().into()),
        ("cpu_usage_ratio", process.cpu_ratio.into()),
        ("resident_bytes", process.resident_bytes.into()),
        ("running_seconds", process.running_seconds.into()),
    ])
}
