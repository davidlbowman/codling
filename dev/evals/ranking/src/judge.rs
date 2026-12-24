use crate::Subject;
use crate::rankings::Score;

/// About as many work orders as a team might look at.
const JUDGED_FIRST: usize = 20;

/// How well a ranking predicted later fixes.
pub(crate) struct Judgement {
    pub area: f64,
    /// Later fixes in the first [`JUDGED_FIRST`].
    pub caught: f64,
    /// How many of the first [`JUDGED_FIRST`] were fixed at all.
    pub hits: usize,
}

/// Goes through functions in ranked order. The area is under the line that
/// plots the share of later fixes found against the share of functions seen.
pub(crate) fn judge(subjects: &[Subject], score: Score) -> Judgement {
    let mut order: Vec<&Subject> = subjects.iter().collect();
    order.sort_by(|a, b| {
        score(b)
            .total_cmp(&score(a))
            .then_with(|| (a.path, a.function.line).cmp(&(b.path, b.function.line)))
    });
    let total: f64 = subjects.iter().map(|s| s.later_fixes).sum();
    let (mut found, mut area) = (0.0, 0.0);
    for s in &order {
        let gain = s.later_fixes / total.max(1.0);
        area += (found + gain / 2.0) / order.len() as f64;
        found += gain;
    }
    let first = &order[..order.len().min(JUDGED_FIRST)];
    Judgement {
        area,
        caught: first.iter().map(|s| s.later_fixes).sum(),
        hits: first.iter().filter(|s| s.later_fixes > 0.0).count(),
    }
}
