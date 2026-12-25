use std::sync::Mutex;

pub struct Account {
    pub id: u32,
    pub cents: Mutex<i64>,
}

pub fn transfer(from: &Account, to: &Account, cents: i64) -> bool {
    let mut source = from.cents.lock().unwrap(); //<
    let mut target = to.cents.lock().unwrap(); //~
    if *source < cents {
        return false;
    }
    *source -= cents;
    *target += cents;
    true
}

pub fn transfer_in_order(from: &Account, to: &Account, cents: i64) {
    let (first, second) = if from.id < to.id { (from, to) } else { (to, from) };
    let mut a = first.cents.lock().unwrap(); //?
    let mut b = second.cents.lock().unwrap(); //?
    let (source, target) = if from.id < to.id { (&mut *a, &mut *b) } else { (&mut *b, &mut *a) };
    *source -= cents;
    *target += cents;
}

pub fn total(accounts: &[Account]) -> i64 {
    accounts.iter().map(|account| *account.cents.lock().unwrap()).sum()
}
