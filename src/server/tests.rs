use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr};
use std::time::Instant;

use super::*;

const SHORT_TIMEOUT: Duration = Duration::from_millis(300);
/// Generous, so that a busy CI machine does not cause false failures.
const TEST_LIMIT: Duration = Duration::from_secs(10);
const REQUEST: &[u8] = b"GET /metrics HTTP/1.1\r\n\r\n";

fn start_server(client_timeout: Duration) -> (SocketAddr, Arc<LatestPage>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let page = Arc::new(LatestPage::new("metric 1\n".into()));
    start(listener, Arc::clone(&page), client_timeout).unwrap();
    (address, page)
}

fn connect(address: SocketAddr) -> TcpStream {
    let stream = TcpStream::connect(address).unwrap();
    stream.set_read_timeout(Some(TEST_LIMIT)).unwrap();
    stream
}

fn exchange(address: SocketAddr, request: &[u8]) -> String {
    let mut stream = connect(address);
    stream.write_all(request).unwrap();
    read_all(&mut stream)
}

fn read_all(stream: &mut TcpStream) -> String {
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

#[test]
fn each_request_sees_the_latest_page() {
    let (address, page) = start_server(TEST_LIMIT);
    assert!(exchange(address, REQUEST).ends_with("metric 1\n"));
    page.replace("metric 2\n".into());
    assert!(exchange(address, REQUEST).ends_with("metric 2\n"));
}

#[test]
fn a_silent_client_is_timed_out() {
    let (address, _page) = start_server(SHORT_TIMEOUT);
    assert!(read_all(&mut connect(address)).starts_with("HTTP/1.1 408 "));
}

#[test]
fn trickling_bytes_does_not_extend_the_deadline() {
    let (address, _page) = start_server(SHORT_TIMEOUT);
    let mut stream = connect(address);
    let started = Instant::now();
    while stream.write_all(b"G").is_ok() {
        assert!(started.elapsed() < TEST_LIMIT, "the server kept the connection open");
        thread::sleep(SHORT_TIMEOUT / 10);
    }
}

#[test]
fn silent_clients_on_every_worker_only_delay_others_until_they_time_out() {
    let (address, _page) = start_server(SHORT_TIMEOUT);
    let _silent: Vec<TcpStream> = (0..WORKER_COUNT * 2).map(|_| connect(address)).collect();
    assert!(exchange(address, REQUEST).starts_with("HTTP/1.1 200 "));
}

#[test]
fn clients_that_disconnect_midway_do_not_use_up_workers() {
    let (address, _page) = start_server(TEST_LIMIT);
    for _ in 0..WORKER_COUNT * 3 {
        connect(address).write_all(b"GET /met").unwrap();
    }
    assert!(exchange(address, REQUEST).starts_with("HTTP/1.1 200 "));
}

#[test]
fn an_oversized_request_still_receives_its_rejection() {
    let (address, _page) = start_server(TEST_LIMIT);
    assert!(exchange(address, &[b'a'; 32 * 1024]).starts_with("HTTP/1.1 431 "));
}

#[test]
fn writing_to_a_client_that_never_reads_stops_at_the_deadline() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let _never_reads = connect(listener.local_addr().unwrap());
    let (stream, _) = listener.accept().unwrap();

    let more_than_socket_buffers_hold = vec![0; 64 * 1024 * 1024];
    let mut client = DeadlineStream::new(&stream, SHORT_TIMEOUT);
    // Windows takes a single write of any size, and only the next one has to wait.
    let mut writes = (0..2).map(|_| client.write_all(&more_than_socket_buffers_hold));
    let error = writes.find_map(Result::err).unwrap();
    assert_eq!(error.kind(), ErrorKind::TimedOut);
}
