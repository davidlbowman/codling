#[derive(Debug, Clone, Copy)]
pub struct Payment {
    pub month: u32,
    pub interest: i64,
    pub principal: i64,
}

#[allow(clippy::cast_possible_truncation)] //~
fn round(cents: f64) -> i64 {
    cents.round() as i64
}

#[expect(clippy::cast_precision_loss, reason = "nobody borrows 90 trillion")]
pub fn schedule(amount: i64, yearly_rate: f64, months: u32) -> Vec<Payment> {
    let rate = yearly_rate / 12.0;
    let fixed = amount as f64 * rate / (1.0 - (1.0 + rate).powi(-(months as i32)));
    let mut left = amount as f64;
    let mut payments = Vec::new();
    for month in 1..=months {
        let interest = left * rate;
        let principal = fixed - interest;
        left -= principal;
        payments.push(Payment { month, interest: round(interest), principal: round(principal) });
    }
    payments
}

#[allow(dead_code, reason = "the yearly letter will need it")] //~
fn yearly_interest(payments: &[Payment], year: u32) -> i64 {
    payments.iter().filter(|p| (p.month - 1) / 12 == year).map(|p| p.interest).sum()
}
