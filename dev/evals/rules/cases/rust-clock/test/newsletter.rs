use std::fmt;

/// When a newsletter goes out.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Instant {
    Now,
    Hour(u8),
}

impl Instant {
    pub fn now() -> Self {
        Instant::Now
    }
}

impl fmt::Display for Instant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Instant::Now => f.write_str("right away"),
            Instant::Hour(hour) => write!(f, "at {hour}:00"),
        }
    }
}

pub struct Issue {
    pub title: String,
    pub send: Instant,
}

pub fn draft(title: &str) -> Issue {
    Issue { title: title.to_owned(), send: Instant::now() }
}

pub fn preview(issue: &Issue) -> String {
    format!("\"{}\" goes out {}", issue.title, issue.send)
}
