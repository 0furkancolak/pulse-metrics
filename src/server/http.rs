//! The small part of HTTP/1.1 a scrape needs: one request per connection, no request body.

use std::io::{self, ErrorKind, Read, Write};

use flate2::Compression;
use flate2::write::GzEncoder;

use crate::page::LatestPage;

#[cfg(test)]
mod tests;

const MAX_HEAD_BYTES: usize = 8 * 1024;
const READ_CHUNK_BYTES: usize = 1024;
const END_OF_HEAD: &[u8] = b"\r\n\r\n";
const METRICS_PATH: &str = "/metrics";
const METRICS_CONTENT_TYPE: &str = "text/plain; version=0.0.4; charset=utf-8";
const PLAIN_CONTENT_TYPE: &str = "text/plain; charset=utf-8";

#[derive(Debug, Clone, Copy, PartialEq)]
enum Method {
    Get,
    Head,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Encoding {
    Plain,
    Gzip,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Request {
    method: Method,
    encoding: Encoding,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Rejection {
    Malformed,
    NotFound,
    MethodNotAllowed,
    TimedOut,
    HeadTooLarge,
}

impl Rejection {
    fn status(self) -> &'static str {
        match self {
            Self::Malformed => "400 Bad Request",
            Self::NotFound => "404 Not Found",
            Self::MethodNotAllowed => "405 Method Not Allowed",
            Self::TimedOut => "408 Request Timeout",
            Self::HeadTooLarge => "431 Request Header Fields Too Large",
        }
    }
}

/// Reads one request and builds its response. Returns `None` when the client left before
/// completing the request.
pub fn respond(client: &mut impl Read, page: &LatestPage) -> io::Result<Option<Vec<u8>>> {
    let request = match read_head(client) {
        Ok(Some(head)) => route(&head),
        Ok(None) => return Ok(None),
        Err(error) if error.kind() == ErrorKind::TimedOut => Err(Rejection::TimedOut),
        Err(error) if error.kind() == ErrorKind::FileTooLarge => Err(Rejection::HeadTooLarge),
        Err(error) => return Err(error),
    };
    Ok(Some(match request {
        Ok(request) => metrics_response(request, &page.current())?,
        Err(rejection) => rejection_response(rejection),
    }))
}

fn read_head(client: &mut impl Read) -> io::Result<Option<Vec<u8>>> {
    let mut head = Vec::new();
    let mut chunk = [0; READ_CHUNK_BYTES];
    loop {
        let count = match client.read(&mut chunk) {
            Ok(0) => return Ok(None),
            Ok(count) => count,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        head.extend_from_slice(&chunk[..count]);
        if let Some(length) = find_end_of_head(&head) {
            head.truncate(length);
            return Ok(Some(head));
        }
        if head.len() >= MAX_HEAD_BYTES {
            return Err(ErrorKind::FileTooLarge.into());
        }
    }
}

fn find_end_of_head(bytes: &[u8]) -> Option<usize> {
    bytes.windows(END_OF_HEAD.len()).position(|window| window == END_OF_HEAD)
}

fn route(head: &[u8]) -> Result<Request, Rejection> {
    let head = str::from_utf8(head).map_err(|_| Rejection::Malformed)?;
    let request_line = head.lines().next().unwrap_or_default();
    let parts: Vec<&str> = request_line.split(' ').collect();
    let [method, target, version] = parts[..] else { return Err(Rejection::Malformed) };
    if method.is_empty() || !target.starts_with('/') || !version.starts_with("HTTP/1.") {
        return Err(Rejection::Malformed);
    }

    let path = target.split('?').next().unwrap_or_default();
    if path != METRICS_PATH {
        return Err(Rejection::NotFound);
    }
    let method = match method {
        "GET" => Method::Get,
        "HEAD" => Method::Head,
        _ => return Err(Rejection::MethodNotAllowed),
    };
    let encoding = if accepts_gzip(head) { Encoding::Gzip } else { Encoding::Plain };
    Ok(Request { method, encoding })
}

fn accepts_gzip(head: &str) -> bool {
    head.lines()
        .filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| name.eq_ignore_ascii_case("accept-encoding"))
        .flat_map(|(_, value)| value.split(','))
        .any(names_gzip)
}

/// A weight of zero, as in `gzip;q=0`, means that gzip is not wanted.
fn names_gzip(offer: &str) -> bool {
    let mut parts = offer.split(';').map(str::trim);
    let is_gzip = parts.next().is_some_and(|name| name.eq_ignore_ascii_case("gzip"));
    let weight = parts.find_map(|part| part.strip_prefix("q=")).map_or(Ok(1.0), str::parse::<f32>);
    is_gzip && weight.is_ok_and(|weight| weight > 0.0)
}

fn metrics_response(request: Request, metrics: &str) -> io::Result<Vec<u8>> {
    let (body, encoding_headers) = match request.encoding {
        Encoding::Plain => (metrics.as_bytes().to_vec(), "Vary: Accept-Encoding\r\n"),
        Encoding::Gzip => (compress(metrics)?, "Vary: Accept-Encoding\r\nContent-Encoding: gzip\r\n"),
    };
    let mut response =
        response_head("200 OK", METRICS_CONTENT_TYPE, body.len(), encoding_headers).into_bytes();
    if request.method == Method::Get {
        response.extend_from_slice(&body);
    }
    Ok(response)
}

fn compress(text: &str) -> io::Result<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(text.as_bytes())?;
    encoder.finish()
}

fn rejection_response(rejection: Rejection) -> Vec<u8> {
    let status = rejection.status();
    let body = format!("{status}\nMetrics are at GET {METRICS_PATH}\n");
    (response_head(status, PLAIN_CONTENT_TYPE, body.len(), "") + &body).into_bytes()
}

fn response_head(status: &str, content_type: &str, body_length: usize, more_headers: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {body_length}\r\n\
         Allow: GET, HEAD\r\n{more_headers}Connection: close\r\n\r\n"
    )
}
