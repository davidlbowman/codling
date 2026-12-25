// needs: chrono
use chrono::{DateTime, Months, NaiveDate, TimeDelta, Utc};

pub struct Loan {
    pub member: u32,
    pub taken: DateTime<Utc>,
    pub renewals: u32,
}

impl Loan {
    pub fn new(member: u32, now: DateTime<Utc>) -> Self {
        Self { member, taken: now, renewals: 0 }
    }

    pub fn due(&self) -> Option<NaiveDate> {
        let months = Months::new(1 + self.renewals);
        self.taken.date_naive().checked_add_months(months)
    }

    pub fn fine_cents(&self, now: DateTime<Utc>) -> i64 {
        let late = match self.due() {
            Some(due) => now.date_naive().signed_duration_since(due),
            None => TimeDelta::zero(),
        };
        late.num_days().max(0) * 25
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_owed_on_the_first_day() {
        let loan = Loan::new(7, Utc::now());
        assert_eq!(loan.fine_cents(Utc::now()), 0);
    }
}
