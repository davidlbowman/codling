use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Refused {
    Empty,
    SoldOut(u32),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refused::Empty => f.write_str("nothing to buy"),
            Refused::SoldOut(id) => write!(f, "no rows in stock for {id}"),
        }
    }
}

/// Implemented by the database, and by a map in tests.
pub trait Stock {
    fn left(&self, product: u32) -> u32;
    fn commit(&mut self, transaction: &Transaction);
}

pub struct Transaction {
    pub lines: BTreeMap<u32, u32>,
}

pub fn check_out(stock: &mut dyn Stock, cart: &[u32]) -> Result<Transaction, Refused> {
    if cart.is_empty() {
        return Err(Refused::Empty);
    }
    let mut lines = BTreeMap::new();
    for product in cart {
        *lines.entry(*product).or_insert(0) += 1;
    }
    if let Some((id, _)) = lines.iter().find(|(id, wanted)| stock.left(**id) < **wanted) {
        return Err(Refused::SoldOut(*id));
    }
    let transaction = Transaction { lines };
    stock.commit(&transaction);
    Ok(transaction)
}
