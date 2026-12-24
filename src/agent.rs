use std::io::{self, ErrorKind, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crate::cli::{OnceOptions, OutputFormat, ServeOptions};
use crate::collector::{Collector, ProcessScope};
use crate::page::LatestPage;
use crate::ranking::TopProcesses;
use crate::{json, prometheus, server, summary};

/// CPU usage is a difference between two readings, so the first snapshot needs a measuring window.
const FIRST_CPU_WINDOW: Duration = Duration::from_millis(500);
const CLIENT_TIMEOUT: Duration = Duration::from_secs(5);

pub fn print_once(options: &OnceOptions) -> io::Result<()> {
    let scope = match options.top_processes {
        Some(_) => ProcessScope::All,
        None => ProcessScope::OwnOnly,
    };
    let mut collector = Collector::new(scope)?;
    thread::sleep(FIRST_CPU_WINDOW);
    let snapshot = collector.collect();
    let top = options.top_processes.zip(snapshot.processes.as_deref());
    let top = top.map(|(count, processes)| TopProcesses::new(processes, count));
    print(&match options.format {
        OutputFormat::Text => summary::render(&snapshot, top.as_ref()),
        OutputFormat::Json => json::render(&snapshot, top.as_ref()),
    })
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
    let mut stdout = io::stdout().lock();
    match stdout.write_all(text.as_bytes()).and_then(|()| stdout.flush()) {
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

/// Unlike `eprintln!`, this does not panic when stderr is closed.
pub fn log(message: &str) {
    let _ = writeln!(io::stderr(), "{message}");
}
