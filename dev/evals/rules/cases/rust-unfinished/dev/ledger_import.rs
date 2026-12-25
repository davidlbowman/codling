use std::collections::BTreeMap;
use std::dbg as show; //?

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub account: String,
    pub cents: i64,
}

pub fn balances(entries: &[Entry]) -> BTreeMap<&str, i64> {
    let mut totals = BTreeMap::new();
    for entry in entries {
        *totals.entry(entry.account.as_str()).or_insert(0) += entry.cents;
    }
    show!(&totals); //~
    totals
}

pub fn parse(text: &str) -> Vec<Entry> {
    text.lines()
        .filter_map(|line| {
            let (account, amount) = line.rsplit_once(' ')?;
            eprintln!("XXX got here {account} {amount}"); //~
            let cents = amount.replace('.', "").parse().ok()?;
            Some(Entry { account: account.to_owned(), cents })
        })
        .collect()
}

pub fn is_balanced(entries: &[Entry]) -> bool {
    entries.iter().map(|entry| entry.cents).sum::<i64>() == 0
}
