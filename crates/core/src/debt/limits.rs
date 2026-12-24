use crate::FunctionMetrics;
use serde::{Deserialize, Serialize};

/// A function up to this complex is a list of steps or settings. It can be long
/// and still easy to follow, and splitting it up rarely helps.
const PLAIN_TANGLE: u32 = 5;

/// What a function may reach before it counts as debt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    pub complexity: u32,
    /// Lines of code. Only counts against functions that also branch.
    pub lines: usize,
    pub nesting: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            complexity: 12,
            lines: 60,
            nesting: 4,
        }
    }
}

impl Limits {
    /// How far a function goes over its limits, in thousandths of a limit.
    /// Whole numbers keep results identical on every machine.
    pub fn tangled_debt(&self, f: &FunctionMetrics) -> u64 {
        let over = |value: u64, limit: u64| (value * 1000 / limit.max(1)).saturating_sub(1000);
        let length = if f.tangle() > PLAIN_TANGLE {
            over(f.own_lines as u64, self.lines as u64)
        } else {
            0
        };
        over(f.tangle().into(), self.complexity.into())
            + length
            + over(f.nesting.into(), self.nesting.into())
    }

    /// Debt for lines that should not be there at all.
    pub fn needless_debt(&self, lines: usize) -> u64 {
        1000 * lines as u64 / self.lines.max(1) as u64
    }
}
