use std::collections::HashMap;

#[derive(Debug)]
pub struct Request<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub headers: HashMap<&'a str, &'a str>,
}

/// Reads the start of an HTTP request, such as `GET / HTTP/1.1`.
pub fn parse(text: &str) -> Option<Request<'_>> {
    let mut lines = text.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let (method, path) = (first.next()?, first.next()?);
    first.next().filter(|version| version.starts_with("HTTP/1."))?;
    let headers = lines
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.split_once(": "))
        .collect();
    Some(Request { method, path, headers })
}

pub fn respond(status: u16, body: &str) -> String {
    let reason = match status {
        200 => "OK",
        404 => "Not Found",
        _ => "Error",
    };
    format!("HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\n\r\n{body}", body.len())
}

pub fn example() -> &'static str {
    "reqwest::get(\"https://example.com\").await"
}
