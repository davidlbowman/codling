//! Deterministic code measurement.
//!
//! The same files always produce the same [`Scan`]: no clock, network,
//! randomness or machine-specific settings feed into it.

mod cache;
mod copies;
mod coverage;
mod cycles;
mod debt;
mod discover;
mod history;
mod language;
mod links;
mod measure;
mod orders;
mod rank;
mod scan;
mod settings;
mod timeline;

pub use copies::{Copies, Copy};
pub use coverage::Coverage;
pub use cycles::{Cycle, Link, cycles};
pub use debt::{Assessment, Debts, Group, Key, Kind, Spot, by_package, length_debt, power, total};
pub use history::run_git;
pub use history::{History, Touch, is_fix};
pub use language::Language;
pub use links::{Import, Reach};
pub use measure::{FileMetrics, FunctionMetrics, measure};
pub use orders::{Effort, Order, Orders, Place};
pub use rank::{Finding, Limits, cost, is_test, rank};
pub(crate) use rank::{test_for, tests_by_subject};
pub use scan::{Commits, PackageTotals, SCHEMA_VERSION, Scan, Skipped, Totals, scan, scan_with};
pub use settings::{SETTINGS_FILE, Settings};
pub use timeline::{Change, Comparison, Step, base, compare, timeline, tracked_branch};
