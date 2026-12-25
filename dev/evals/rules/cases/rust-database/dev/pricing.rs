use std::collections::HashMap;

pub struct Row {
    pub sku: String,
    pub cents: u64,
}

/// An in-memory price list. It is filled from the `prices` table elsewhere.
#[derive(Default)]
pub struct Prices {
    rows: HashMap<String, Row>,
}

impl Prices {
    pub fn insert(&mut self, row: Row) {
        self.rows.insert(row.sku.clone(), row);
    }

    pub fn query(&self, sku: &str) -> Option<&Row> {
        self.rows.get(sku)
    }

    pub fn execute(&mut self, discount: Discount) -> usize {
        let mut changed = 0;
        for row in self.rows.values_mut().filter(|row| row.cents >= discount.from) {
            row.cents -= row.cents * discount.percent / 100;
            changed += 1;
        }
        changed
    }
}

pub struct Discount {
    pub from: u64,
    pub percent: u64,
}

pub fn total(prices: &Prices, skus: &[&str]) -> u64 {
    skus.iter().filter_map(|sku| prices.query(sku)).map(|row| row.cents).sum()
}
