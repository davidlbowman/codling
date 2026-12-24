use codling_core::DebtKind;

/// What each kind of debt looks like in a fight.
pub fn foe_name(kind: DebtKind) -> &'static str {
    match kind {
        DebtKind::Tangled => "Snarlknot",
        DebtKind::Copied => "The Echo Twins",
        DebtKind::Circular => "Loopmaw",
        DebtKind::Unused => "Dustwraith",
    }
}
