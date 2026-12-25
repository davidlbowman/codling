// needs: reqwest
use reqwest::header::{HeaderMap, HeaderValue, LOCATION};
use reqwest::{Method, StatusCode, Url};

#[derive(Debug, PartialEq)]
pub enum Verdict {
    Fine,
    Moved(Url),
    Broken(StatusCode),
}

pub fn judge(asked: &Url, status: StatusCode, headers: &HeaderMap) -> Verdict {
    if status.is_success() {
        return Verdict::Fine;
    }
    let target = headers
        .get(LOCATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|target| asked.join(target).ok());
    match target {
        Some(target) if status.is_redirection() => Verdict::Moved(target),
        _ => Verdict::Broken(status),
    }
}

pub fn method(is_download: bool) -> Method {
    if is_download { Method::HEAD } else { Method::GET }
}

pub fn headers(agent: &'static str) -> HeaderMap {
    HeaderMap::from_iter([(reqwest::header::USER_AGENT, HeaderValue::from_static(agent))])
}
