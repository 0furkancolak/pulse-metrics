use std::io::Cursor;

use super::*;

const PAGE: &str = "metric 1\n";

fn respond_to(request: &str) -> Option<String> {
    let page = LatestPage::new(PAGE.into());
    let response = respond(&mut Cursor::new(request), &page).unwrap();
    response.map(|bytes| String::from_utf8(bytes).unwrap())
}

#[track_caller]
fn assert_status(request: &str, status: &str) {
    let response = respond_to(request).unwrap();
    assert!(response.starts_with(&format!("HTTP/1.1 {status} ")), "{request:?} got {response:?}");
}

#[test]
fn get_returns_the_page_with_its_format_version() {
    let response = respond_to("GET /metrics?x=1 HTTP/1.1\r\nHost: a\r\n\r\n").unwrap();
    let (head, body) = response.split_once("\r\n\r\n").unwrap();
    assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(head.contains("Content-Type: text/plain; version=0.0.4; charset=utf-8\r\n"));
    assert!(head.contains(&format!("Content-Length: {}\r\n", PAGE.len())));
    assert_eq!(body, PAGE);
}

#[test]
fn head_describes_the_page_without_sending_it() {
    let response = respond_to("HEAD /metrics HTTP/1.0\r\n\r\n").unwrap();
    assert!(response.contains(&format!("Content-Length: {}\r\n", PAGE.len())));
    assert!(response.ends_with("\r\n\r\n"));
}

#[test]
fn wrong_paths_and_methods_are_refused() {
    assert_status("GET / HTTP/1.1\r\n\r\n", "404");
    assert_status("GET /metrics/x HTTP/1.1\r\n\r\n", "404");
    assert_status("POST /metrics HTTP/1.1\r\n\r\n", "405");
}

#[test]
fn malformed_requests_are_refused() {
    for request in [
        "\r\n\r\n",
        "GET\r\n\r\n",
        "GET /metrics\r\n\r\n",
        "GET /metrics SMTP\r\n\r\n",
        "GET  /metrics HTTP/1.1\r\n\r\n",
        "GET metrics HTTP/1.1\r\n\r\n",
    ] {
        assert_status(request, "400");
    }
}

#[test]
fn bytes_that_are_not_text_are_refused() {
    assert_eq!(route(b"GET /\xff HTTP/1.1"), Err(Rejection::Malformed));
}

#[test]
fn endless_headers_are_cut_off() {
    assert_status(&format!("GET /metrics HTTP/1.1\r\nX: {}", "a".repeat(MAX_HEAD_BYTES)), "431");
}

#[test]
fn a_client_that_leaves_early_gets_nothing() {
    assert_eq!(respond_to(""), None);
    assert_eq!(respond_to("GET /metrics HTTP/1.1\r\n"), None);
}

#[test]
fn pages_are_compressed_for_clients_that_ask() {
    let page = LatestPage::new(PAGE.repeat(1000));
    let request = "GET /metrics HTTP/1.1\r\nACCEPT-encoding: br, gzip;q=0.5\r\n\r\n";
    let response = respond(&mut Cursor::new(request), &page).unwrap().unwrap();
    let head_length = find_end_of_head(&response).unwrap();
    let head = str::from_utf8(&response[..head_length]).unwrap();
    let body = &response[head_length + END_OF_HEAD.len()..];
    assert!(head.contains("Content-Encoding: gzip\r\n"), "{head}");
    assert!(head.contains(&format!("Content-Length: {}\r\n", body.len())), "{head}");
    assert!(body.len() < PAGE.len() * 100);
    let mut text = String::new();
    flate2::read::GzDecoder::new(body).read_to_string(&mut text).unwrap();
    assert_eq!(text, PAGE.repeat(1000));
}

#[test]
fn pages_stay_plain_for_everyone_else() {
    for offer in ["identity", "gzip;q=0", "gzip; q=0.0", "gzip;q=x", "x-gzip2"] {
        let request = format!("GET /metrics HTTP/1.1\r\nAccept-Encoding: {offer}\r\n\r\n");
        let response = respond_to(&request).unwrap();
        assert!(response.ends_with(PAGE) && !response.contains("Content-Encoding"), "{offer}: {response}");
    }
}
