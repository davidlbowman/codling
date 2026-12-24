use crate::Subject;
use codling_core::{Touch, cost, count_fixes};

pub(crate) type Score = fn(&Subject) -> f64;

fn recent(touches: &[Touch], half_life: f64) -> f64 {
    touches
        .iter()
        .map(|t| 0.5f64.powf(t.age as f64 / half_life))
        .sum()
}

/// Codling, and simpler rankings it has to beat.
pub(crate) fn rankings() -> Vec<(&'static str, Score)> {
    vec![
        ("longest", |s| s.function.lines as f64),
        ("complexity", |s| s.function.complexity.into()),
        ("debt", |s| s.debt),
        ("file changes", |s| s.file_touches.len() as f64),
        ("shipped before", |s| {
            (1.0 + s.debt) * s.file_touches.len() as f64 / s.file_lines
        }),
        ("changes", |s| s.touches.len() as f64),
        ("changes, then file", |s| {
            s.touches.len() as f64 + 0.1 * s.file_touches.len() as f64
        }),
        ("recent 250", |s| recent(s.touches, 250.0)),
        ("recent 500", |s| recent(s.touches, 500.0)),
        ("recent 1000", |s| recent(s.touches, 1000.0)),
        ("fixes", |s| count_fixes(s.touches) as f64),
        ("changes+fixes", |s| {
            s.touches.len() as f64 + count_fixes(s.touches) as f64
        }),
        ("debt*changes", |s| s.debt * (1.0 + s.touches.len() as f64)),
        ("sqrt(debt)*changes", |s| {
            s.debt.sqrt() * (0.5 + s.touches.len() as f64)
        }),
        ("ln(debt)*recent 500", |s| {
            (2.0 + s.debt).ln() * (0.1 + recent(s.touches, 500.0))
        }),
        ("codling", |s| {
            cost((s.debt * 1000.0).round() as u64, s.touches, s.file_touches) as f64
        }),
    ]
}
