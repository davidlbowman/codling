//! Deterministic code measurement.
//!
//! The same files always produce the same [`Scan`]: no clock, network,
//! randomness or machine-specific settings feed into it.

mod cache;
mod copies;
mod discover;
mod history;
mod language;
mod measure;
mod rank;
mod scan;

pub use copies::{Copies, Copy};
pub use history::{History, Touch, is_fix};
pub use language::Language;
pub use measure::{FileMetrics, FunctionMetrics, measure};
pub use rank::{Finding, Limits, cost, is_test, rank};
pub use scan::{PackageTotals, SCHEMA_VERSION, Scan, Skipped, Totals, scan};
