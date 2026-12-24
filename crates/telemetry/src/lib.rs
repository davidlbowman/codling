//! Traces and events for people who work on Codling.
//!
//! Releases are built without the `export` feature. Then these functions only
//! run what they are given, and there is no code that could send anything.

#[cfg(feature = "export")]
mod export;
#[cfg(not(feature = "export"))]
mod off;

#[cfg(feature = "export")]
pub use export::{Facts, claude_environment, in_span, join, record};
#[cfg(not(feature = "export"))]
pub use off::{Facts, claude_environment, in_span, join, record};

/// Something known about a run.
#[derive(Clone, Debug, PartialEq)]
pub enum Fact {
    Text(String),
    Number(f64),
}

impl From<&str> for Fact {
    fn from(text: &str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for Fact {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<f64> for Fact {
    fn from(number: f64) -> Self {
        Self::Number(number)
    }
}
