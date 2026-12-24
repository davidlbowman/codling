//! Deterministic code measurement.
//!
//! The same files always produce the same results: no clock, network, randomness
//! or machine-specific settings feed into them.
//!
//! Data flows one way: [`scan`] measures files, [`Assessment`] finds the debt in
//! them, and [`WorkOrders`] says what to do about it. [`History`] adds how often
//! code changes, [`Standards`] checks what a team decided, and [`timeline`] and [`compare`] look at debt over time.

mod compare;
mod coverage;
mod debt;
mod format;
mod git;
mod hash;
mod languages;
mod paths;
mod scan;
mod settings;
mod source;
mod standards;
mod timeline;
mod work_orders;

pub use compare::{Change, Comparison, compare};
pub use coverage::Coverage;
pub use debt::{
    Assessment, CopyGroup, CopyIndex, Cycle, CycleStep, DebtKey, DebtKind, Debts, Health, Limits,
    NearCopy, find_cycles, health_by_package,
};
pub use format::{format_debt, format_power};
pub use git::{
    History, Touch, branch_start, check_out, count_fixes, git, is_fix, snapshot, tracked_branch,
};
pub use languages::{Import, Language, Reach};
pub use paths::is_test;
pub use scan::{
    CommitScanner, PackageTotals, SCHEMA_VERSION, Scan, Skipped, Spot, Totals, scan, scan_with,
};
pub use settings::{SETTINGS_FILE, Settings};
pub use source::{FileMetrics, FunctionMetrics, measure};
pub use standards::{
    Fit, LIBRARY, LintFinding, Offer, Place, Rewritten, STANDARDS_DIRECTORY, Standard,
    StandardChange, Standards, Way, needs_home, offers, standard_files, standard_path, with_homes,
    write_standard,
};
pub use timeline::{Step, timeline};
pub use work_orders::{Effort, Finding, RelatedCode, WorkOrder, WorkOrders, cost, heat, rank};
