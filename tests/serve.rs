mod support;

use std::collections::HashSet;
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use support::{RunningAgent, agent_command, sample_value};

const COLLECTIONS: &str = "pulse_metrics_collections_total";

#[test]
fn page_is_a_valid_exposition_with_every_measurement() {
    let page = RunningAgent::start().scrape();
    for name in [
        "host_cpu_usage_ratio{",
        "host_uptime_seconds ",
        "host_memory_total_bytes ",
        "host_network_receive_bytes_total{",
        "process_resident_memory_bytes ",
    ] {
        sample_value(&page, name);
    }
    // Windows does not measure a load average, and a made up 0 would be wrong.
    assert_eq!(page.contains("\nhost_load1 "), !cfg!(windows));
    assert_valid_exposition(&page);
}

/// Every sample follows the TYPE line of its own metric, has a numeric value and is unique.
fn assert_valid_exposition(page: &str) {
    assert!(page.ends_with('\n'));
    let mut current_metric = "";
    let mut seen = HashSet::new();
    for line in page.lines().filter(|line| !line.starts_with("# HELP ")) {
        if let Some(declaration) = line.strip_prefix("# TYPE ") {
            let (name, kind) = declaration.split_once(' ').unwrap();
            assert_eq!(kind == "counter", name.ends_with("_total"), "{line}");
            assert!(seen.insert(name), "{name} is declared twice");
            current_metric = name;
            continue;
        }
        let (series, value) = line.rsplit_once(' ').unwrap();
        assert_eq!(series.split('{').next(), Some(current_metric), "{line}");
        assert!(value.parse::<f64>().is_ok(), "{line}");
        assert!(series == current_metric || seen.insert(series), "{series} is repeated");
    }
}

#[test]
fn slow_scrapers_do_not_delay_collection() {
    let agent = RunningAgent::start();
    let before = sample_value(&agent.scrape(), COLLECTIONS);
    let _silent: Vec<TcpStream> = (0..4).map(|_| agent.connect()).collect();
    thread::sleep(Duration::from_secs(4));

    // This scrape waits for a silent client to time out, but shows collections made meanwhile.
    let after = sample_value(&agent.scrape(), COLLECTIONS);
    assert!(after >= before + 3.0, "only went from {before} to {after}");
}

#[cfg(unix)]
#[test]
fn signals_stop_the_agent_and_free_its_port() {
    use std::os::unix::process::ExitStatusExt;

    for (name, number) in [("-TERM", 15), ("-INT", 2)] {
        let mut agent = RunningAgent::start();
        let _open_connection = agent.connect();
        assert_eq!(agent.signal(name).signal(), Some(number));
        assert!(TcpStream::connect(agent.address).is_err());
    }
}

/// What Ctrl+C and Ctrl+Break do in a console.
#[cfg(windows)]
#[test]
fn ctrl_break_stops_the_agent_and_frees_its_port() {
    const STATUS_CONTROL_C_EXIT: u32 = 0xC000_013A;

    let mut agent = RunningAgent::start();
    let _open_connection = agent.connect();
    assert_eq!(agent.press_ctrl_break().code(), Some(STATUS_CONTROL_C_EXIT.cast_signed()));
    assert!(TcpStream::connect(agent.address).is_err());
}

#[test]
fn an_occupied_port_is_reported() {
    let occupied = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = occupied.local_addr().unwrap().to_string();
    let output = agent_command().args(["serve", "--listen", &address]).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8(output.stderr).unwrap().contains(&format!("cannot listen on {address}")));
}
