// needs: time
use time::format_description::well_known::Rfc3339;
use time::{Duration, OffsetDateTime};

#[derive(Debug)]
pub struct Entry {
    pub who: String,
    pub what: String,
    pub at: OffsetDateTime,
}

pub fn record(who: &str, what: &str) -> Entry {
    Entry {
        who: who.to_owned(),
        what: what.to_owned(),
        at: OffsetDateTime::now_utc(), //~
    }
}

pub fn line(entry: &Entry) -> Result<String, time::error::Format> {
    Ok(format!("{} {} {}", entry.at.format(&Rfc3339)?, entry.who, entry.what))
}

pub fn drop_old(entries: &mut Vec<Entry>, keep: Duration) {
    let oldest = OffsetDateTime::now_utc() - keep; //~
    entries.retain(|entry| entry.at >= oldest);
}

pub fn from_unix(seconds: i64) -> Result<OffsetDateTime, time::error::ComponentRange> {
    OffsetDateTime::from_unix_timestamp(seconds)
}
