//! Traces for people who work on Codling. Releases are built without the
//! `telemetry` feature, so they have no code that could send anything.

#[cfg(not(feature = "telemetry"))]
mod off;

#[cfg(feature = "telemetry")]
pub use codling_telemetry::{Facts, claude_environment, in_span, join, record};
#[cfg(not(feature = "telemetry"))]
pub(crate) use off::{Facts, claude_environment, in_span, join, record};
