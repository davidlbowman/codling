use std::collections::HashMap;

pub struct Wallet {
    holdings: HashMap<&'static str, f64>,
}

impl Wallet {
    pub fn value(&self, prices: &HashMap<&'static str, f64>) -> f64 {
        self.holdings
            .iter() //?
            .map(|(coin, amount)| amount * prices.get(coin).unwrap_or(&0.0))
            .sum()
    }

    pub fn merge(&mut self, other: Wallet) {
        for (coin, amount) in other.holdings {
            *self.holdings.entry(coin).or_insert(0.0) += amount;
        }
    }

    pub fn print(&self) {
        println!("{:?}", self.holdings); //~
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_all() {
        let wallet = Wallet { holdings: HashMap::from([("btc", 1.0), ("eth", 2.0)]) };
        for (coin, amount) in &wallet.holdings {
            println!("{coin} {amount}");
        }
        assert!(wallet.value(&HashMap::new()) < 0.1);
    }
}
