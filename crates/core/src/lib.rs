//! Deterministic code measurement.
//!
//! The same files always produce the same [`Scan`]: no clock, network,
//! randomness or machine-specific settings feed into it.

mod discover;
mod language;
mod measure;
mod scan;

pub use language::Language;
pub use measure::{FileMetrics, FunctionMetrics, measure};
pub use scan::{PackageTotals, SCHEMA_VERSION, Scan, Skipped, Totals, scan};
