//! Finds technical debt and adds it up, on one scale for every kind: 1000 is one
//! whole limit too much.

mod assessment;
mod copies;
mod cycles;
mod knots;
mod limits;
mod modules;
mod unused;

pub use assessment::{Assessment, DebtKey, health_by_package};
pub use copies::{CopyGroup, CopyIndex, NearCopy};
pub use cycles::{Cycle, CycleStep, find_cycles};
pub use limits::Limits;

use serde::{Deserialize, Serialize};
use std::ops::AddAssign;

/// How much debt per 1000 lines halves the power.
const HALF_POWER: u64 = 3000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DebtKind {
    /// A function that is hard to follow.
    Tangled,
    /// Functions that are near copies of each other.
    Copied,
    /// Files that import each other.
    Circular,
    /// A function nothing calls.
    Unused,
}

impl DebtKind {
    pub const ALL: [Self; 4] = [Self::Tangled, Self::Copied, Self::Circular, Self::Unused];

    pub fn name(self) -> &'static str {
        match self {
            Self::Tangled => "tangled",
            Self::Copied => "copied",
            Self::Circular => "circular",
            Self::Unused => "unused",
        }
    }
}

impl std::str::FromStr for DebtKind {
    type Err = std::io::Error;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let names = Self::ALL.map(Self::name);
        let found = Self::ALL.into_iter().find(|k| k.name() == name);
        let message = || format!("use one of {}", names.join(", "));
        found.ok_or_else(|| std::io::Error::other(message()))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Debts {
    pub tangled: u64,
    pub copied: u64,
    pub circular: u64,
    pub unused: u64,
}

impl Debts {
    pub fn of(&self, kind: DebtKind) -> u64 {
        match kind {
            DebtKind::Tangled => self.tangled,
            DebtKind::Copied => self.copied,
            DebtKind::Circular => self.circular,
            DebtKind::Unused => self.unused,
        }
    }

    pub fn total(&self) -> u64 {
        DebtKind::ALL.iter().map(|k| self.of(*k)).sum()
    }
}

impl AddAssign<(DebtKind, u64)> for Debts {
    fn add_assign(&mut self, (kind, debt): (DebtKind, u64)) {
        *match kind {
            DebtKind::Tangled => &mut self.tangled,
            DebtKind::Copied => &mut self.copied,
            DebtKind::Circular => &mut self.circular,
            DebtKind::Unused => &mut self.unused,
        } += debt;
    }
}

/// How much code there is, and how much debt it carries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Health {
    /// Lines that are not blank, without tests and languages we cannot parse.
    pub lines: usize,
    pub debt: Debts,
}

impl Health {
    /// From 0 to 1000, where 1000 is no debt at all. It depends on debt per line,
    /// so growing does not make a repo weaker by itself.
    pub fn power(&self) -> u64 {
        let density = self.debt.total() * 1000 / (self.lines as u64).max(1);
        1000 * HALF_POWER / (HALF_POWER + density)
    }
}
