//! The small part of HTTP/1.1 a scrape needs: one request per connection, no request body.

use std::io::{self, ErrorKind, Read};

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
    let method = match read_head(client) {
        Ok(Some(head)) => route(&head),
        Ok(None) => return Ok(None),
        Err(error) if error.kind() == ErrorKind::TimedOut => Err(Rejection::TimedOut),
        Err(error) if error.kind() == ErrorKind::FileTooLarge => Err(Rejection::HeadTooLarge),
        Err(error) => return Err(error),
    };
    Ok(Some(match method {
        Ok(method) => metrics_response(method, &page.current()),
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

fn route(head: &[u8]) -> Result<Method, Rejection> {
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
    match method {
        "GET" => Ok(Method::Get),
        "HEAD" => Ok(Method::Head),
        _ => Err(Rejection::MethodNotAllowed),
    }
}

fn metrics_response(method: Method, metrics: &str) -> Vec<u8> {
    let mut response = response_head("200 OK", METRICS_CONTENT_TYPE, metrics.len());
    if method == Method::Get {
        response.push_str(metrics);
    }
    response.into_bytes()
}

fn rejection_response(rejection: Rejection) -> Vec<u8> {
    let status = rejection.status();
    let body = format!("{status}\nMetrics are at GET {METRICS_PATH}\n");
    (response_head(status, PLAIN_CONTENT_TYPE, body.len()) + &body).into_bytes()
}

fn response_head(status: &str, content_type: &str, body_length: usize) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {body_length}\r\n\
         Allow: GET, HEAD\r\nConnection: close\r\n\r\n"
    )
}
