mod deadline;
mod http;
#[cfg(test)]
mod tests;

use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::agent;
use crate::page::LatestPage;
use deadline::DeadlineStream;

/// A fixed number of threads bounds memory use no matter how many clients connect.
const WORKER_COUNT: usize = 4;
/// Keeps a persistent accept failure, such as running out of file descriptors, from busy looping.
const ACCEPT_RETRY_DELAY: Duration = Duration::from_millis(100);
const DRAIN_TIMEOUT: Duration = Duration::from_millis(500);
const MAX_DRAINED_BYTES: u64 = 64 * 1024;

/// Answers clients in background threads. A client gets `client_timeout` to send
/// its request and the same again to read the response.
pub fn start(listener: TcpListener, page: Arc<LatestPage>, client_timeout: Duration) -> io::Result<()> {
    let listener = Arc::new(listener);
    for index in 0..WORKER_COUNT {
        let listener = Arc::clone(&listener);
        let page = Arc::clone(&page);
        thread::Builder::new()
            .name(format!("http-{index}"))
            .spawn(move || accept_forever(&listener, &page, client_timeout))?;
    }
    Ok(())
}

fn accept_forever(listener: &TcpListener, page: &LatestPage, client_timeout: Duration) {
    loop {
        match listener.accept() {
            // A client that disconnects or stalls only loses its own response.
            Ok((stream, _)) => drop(answer(stream, page, client_timeout)),
            Err(error) => {
                agent::log(&format!("cannot accept a connection: {error}"));
                thread::sleep(ACCEPT_RETRY_DELAY);
            }
        }
    }
}

fn answer(stream: TcpStream, page: &LatestPage, client_timeout: Duration) -> io::Result<()> {
    let mut request = DeadlineStream::new(&stream, client_timeout);
    let Some(response) = http::respond(&mut request, page)? else { return Ok(()) };
    // A separate deadline, so that a client that ran out of time can still be told so.
    DeadlineStream::new(&stream, client_timeout).write_all(&response)?;
    close_gracefully(&stream)
}

/// Closing with unread input makes the kernel reset the connection, which can destroy the response
/// before the client reads it. Discarding a bounded amount first avoids that.
fn close_gracefully(stream: &TcpStream) -> io::Result<()> {
    stream.shutdown(Shutdown::Write)?;
    let unread = DeadlineStream::new(stream, DRAIN_TIMEOUT);
    io::copy(&mut unread.take(MAX_DRAINED_BYTES), &mut io::sink())?;
    Ok(())
}
