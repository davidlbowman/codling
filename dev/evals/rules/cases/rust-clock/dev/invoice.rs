// needs: chrono
use chrono::{DateTime, Datelike, Days, Local, NaiveDate, Utc};

pub struct Invoice {
    pub number: u32,
    pub issued: DateTime<Utc>,
    pub due: NaiveDate,
}

impl Invoice {
    pub fn issue(number: u32, terms: u64) -> Option<Self> {
        let issued = Utc::now(); //~
        let due = issued.date_naive().checked_add_days(Days::new(terms))?;
        Some(Self { number, issued, due })
    }

    pub fn is_overdue(&self) -> bool {
        self.due < Local::now().date_naive() //~
    }

    pub fn is_overdue_on(&self, day: NaiveDate) -> bool {
        self.due < day
    }

    pub fn reference(&self) -> String {
        format!("{}-{:05}", self.issued.year(), self.number)
    }
}

pub fn parse_due(text: &str) -> Result<NaiveDate, chrono::ParseError> {
    NaiveDate::parse_from_str(text, "%d.%m.%Y")
}
