use codling_core::Kind;

/// What each kind of debt looks like in a fight.
pub fn foe_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Tangled => "Snarlknot",
        Kind::Copied => "The Echo Twins",
        Kind::Circular => "Loopmaw",
        Kind::Unused => "Dustwraith",
    }
}
