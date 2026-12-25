#![allow(clippy::too_many_lines)] //~

pub enum Region {
    North,
    South,
    Islands,
}

#[allow(clippy::too_many_arguments, reason = "the order follows the columns of the tax form")]
pub fn total(
    region: Region,
    wages: i64,
    rent: i64,
    interest: i64,
    gifts: i64,
    travel: i64,
    meals: i64,
    children: i64,
) -> i64 {
    let income = wages + rent + interest + gifts;
    let deductions = travel + meals / 2 + children * 120_000;
    let taxable = (income - deductions).max(0);
    match region {
        Region::North => taxable * 31 / 100,
        Region::South => taxable * 28 / 100,
        Region::Islands => taxable * 19 / 100,
    }
}

#[expect(clippy::cast_precision_loss)] //~
pub fn rate(tax: i64, income: i64) -> f64 {
    tax as f64 / income as f64
}
