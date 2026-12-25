//! Identifiers of tenants. `#![allow(dead_code)]` used to be here, and hid three unused types.

use std::fmt;
use std::num::NonZeroU32;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TenantId(NonZeroU32);

impl TenantId {
    pub const SYSTEM: Self = Self(NonZeroU32::MIN);

    pub fn new(raw: u32) -> Option<Self> {
        NonZeroU32::new(raw).map(Self)
    }

    /// Marks the id as unsafe to show in an address, because it can be guessed.
    pub fn is_guessable(self) -> bool {
        self.0.get() < 10_000
    }
}

impl fmt::Display for TenantId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "tenant-{}", self.0)
    }
}

#[deprecated(note = "use TenantId::new, which refuses zero")]
pub fn tenant(raw: u32) -> TenantId {
    TenantId::new(raw).unwrap_or(TenantId::SYSTEM)
}
