use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Debug)]
pub struct Payment {
    pub payee: String,
    pub cents: i64,
}

pub fn by_payee(payments: &[Payment]) -> BTreeMap<&str, i64> {
    let mut totals = BTreeMap::new();
    for payment in payments {
        *totals.entry(payment.payee.as_str()).or_insert(0) += payment.cents;
    }
    totals
}

pub fn from_unknown(payments: &[Payment], known: &[String]) -> Vec<Payment> {
    let known: HashSet<&str> = known.iter().map(String::as_str).collect();
    payments
        .iter()
        .filter(|payment| !known.contains(payment.payee.as_str()))
        .cloned()
        .collect()
}

pub fn biggest(payments: &[Payment]) -> Result<&Payment, &'static str> {
    payments.iter().max_by_key(|payment| payment.cents).ok_or("no payments")
}

pub fn parse(line: &str) -> Option<Payment> {
    let (payee, amount) = line.rsplit_once(',')?;
    let cents = amount.trim().parse().ok()?;
    Some(Payment { payee: payee.to_owned(), cents })
}
