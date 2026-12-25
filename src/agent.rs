use std::io::{self, ErrorKind, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crate::alerts;
use crate::cli::{OnceOptions, OutputFormat, Repeat, ServeOptions};
use crate::collector::{Collector, ProcessScope};
use crate::page::LatestPage;
use crate::ranking::TopProcesses;
use crate::snapshot::Snapshot;
use crate::{json, prometheus, server, settings, summary, watch};

/// CPU usage is a difference between two readings, so the first snapshot needs a measuring window.
pub const FIRST_CPU_WINDOW: Duration = Duration::from_millis(500);
const CLIENT_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Fine,
    /// A limit from the settings file is exceeded.
    LimitExceeded,
}

pub fn once(options: &OnceOptions) -> io::Result<Outcome> {
    let settings = settings::load()?;
    if let Repeat::Every(interval) = options.repeat {
        watch::run(options, interval, &settings)?;
        return Ok(Outcome::Fine);
    }
    let snapshot = measure_once(options)?;
    print(&render(&snapshot, options))?;
    let alerts = alerts::check(&settings.thresholds, &snapshot, Some(snapshot.cpu.average_ratio));
    alerts.iter().for_each(|alert| log(&format!("alert: {alert}")));
    Ok(if alerts.is_empty() { Outcome::Fine } else { Outcome::LimitExceeded })
}

fn measure_once(options: &OnceOptions) -> io::Result<Snapshot> {
    let scope = match options.top_processes {
        Some(_) => ProcessScope::All,
        None => ProcessScope::OwnOnly,
    };
    let mut collector = Collector::new(scope)?;
    thread::sleep(FIRST_CPU_WINDOW);
    Ok(collector.collect())
}

pub fn render(snapshot: &Snapshot, options: &OnceOptions) -> String {
    let top = options.top_processes.zip(snapshot.processes.as_deref());
    let top = top.map(|(count, processes)| TopProcesses::new(processes, count));
    match options.format {
        OutputFormat::Text => summary::render(snapshot, top.as_ref()),
        OutputFormat::Json => json::render(snapshot, top.as_ref()),
    }
}

/// Collects on the calling thread until the process is stopped. Clients are answered by other
/// threads that only ever see finished pages.
pub fn serve(options: &ServeOptions) -> io::Result<()> {
    let listener = bind(options.listen)?;
    let address = listener.local_addr()?;

    let mut collector = Collector::new(ProcessScope::OwnOnly)?;
    thread::sleep(FIRST_CPU_WINDOW);
    let page = Arc::new(LatestPage::new(prometheus::render(&collector.collect())));
    server::start(listener, Arc::clone(&page), CLIENT_TIMEOUT)?;

    log(&format!("listening on http://{address}/metrics, collecting every {:?}", options.interval));
    if !address.ip().is_loopback() {
        log("warning: other machines may be able to read these metrics, there is no authentication");
    }
    collect_forever(&mut collector, &page, options.interval)
}

fn collect_forever(collector: &mut Collector, page: &LatestPage, interval: Duration) -> ! {
    let mut previous_start = Instant::now();
    loop {
        // Subtracting the time already spent keeps the schedule from drifting.
        thread::sleep(interval.saturating_sub(previous_start.elapsed()));
        previous_start = Instant::now();
        page.replace(prometheus::render(&collector.collect()));
    }
}

fn bind(address: SocketAddr) -> io::Result<TcpListener> {
    TcpListener::bind(address)
        .map_err(|error| io::Error::new(error.kind(), format!("cannot listen on {address}: {error}")))
}

/// Writes to stdout. A reader that closed the pipe early, such as `head`, is not a failure.
pub fn print(text: &str) -> io::Result<()> {
    match write_to_stdout(text) {
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

pub fn write_to_stdout(text: &str) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    stdout.write_all(text.as_bytes())?;
    stdout.flush()
}

/// Unlike `eprintln!`, this does not panic when stderr is closed.
pub fn log(message: &str) {
    let _ = writeln!(io::stderr(), "{message}");
}
