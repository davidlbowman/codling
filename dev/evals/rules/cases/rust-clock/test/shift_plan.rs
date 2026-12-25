// needs: jiff
use jiff::civil::{Date, date};
use jiff::{Timestamp, ToSpan, ZonedDateTime};

pub struct Shift {
    pub nurse: String,
    pub day: Date,
}

pub fn today() -> Date {
    ZonedDateTime::now().date() //~
}

pub fn tomorrow(shifts: &[Shift], today: Date) -> Vec<&Shift> {
    let Ok(next) = today.checked_add(1.day()) else {
        return Vec::new();
    };
    shifts.iter().filter(|shift| shift.day == next).collect()
}

pub fn confirm(shift: &Shift) -> String {
    let at = Timestamp::now(); //~
    format!("{} confirmed {} at {at}", shift.nurse, shift.day)
}

pub fn opening_day() -> Date {
    date(2026, 3, 1)
}
