//! How numbers are shown to people.

/// Power goes from 0 to 1000 and is shown out of 100, so `725` is `72.5`.
pub fn format_power(power: u64) -> String {
    format!("{}.{}", power / 10, power % 10)
}

/// Debt is counted in thousandths of a limit, so `1250` is `1.25`.
pub fn format_debt(debt: u64) -> String {
    format!("{}.{:02}", debt / 1000, debt % 1000 / 10)
}
