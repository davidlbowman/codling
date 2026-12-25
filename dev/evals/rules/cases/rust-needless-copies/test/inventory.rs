use std::collections::BTreeMap;

pub type Stock = BTreeMap<String, u32>;

pub fn merge(mut left: Stock, right: Stock) -> Stock {
    for (name, count) in &right {
        *left.entry(name.clone()).or_default() += *count; //~
    }
    left
}

pub fn restock(stock: &mut Stock, name: &str, count: u32) {
    match stock.get_mut(name) {
        Some(current) => *current += count,
        None => {
            stock.insert(name.to_owned(), count);
        }
    }
}

pub fn low(stock: &Stock) -> Vec<String> {
    stock
        .iter()
        .filter(|(_, count)| **count < 5)
        .map(|(name, _)| name.clone())
        .collect()
}

pub fn describe(stock: &Stock) -> String {
    let mut text = String::new();
    for (name, count) in Clone::clone(stock) { //~
        text.push_str(&name);
        text.push_str(if count == 0 { ": none\n" } else { ": some\n" });
    }
    text
}
