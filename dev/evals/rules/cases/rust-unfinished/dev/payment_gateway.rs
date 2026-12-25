#[derive(Debug, PartialEq, Eq)]
pub enum Charge {
    Accepted { reference: u64 },
    Declined,
}

pub trait Gateway {
    fn charge(&mut self, cents: u64) -> Charge;

    fn refund(&mut self, reference: u64) -> bool;

    fn name(&self) -> &str {
        "gateway"
    }
}

pub struct Ledger {
    pub taken: Vec<u64>,
}

impl Gateway for Ledger {
    fn charge(&mut self, cents: u64) -> Charge {
        if cents == 0 {
            return Charge::Declined;
        }
        self.taken.push(cents);
        Charge::Accepted { reference: self.taken.len() as u64 }
    }

    fn refund(&mut self, _reference: u64) -> bool {
        unimplemented!("refunds come with the next milestone") //~
    }
}

pub struct Voucher(pub u64);

impl Gateway for Voucher {
    fn charge(&mut self, cents: u64) -> Charge {
        match self.0.checked_sub(cents) {
            Some(left) => {
                self.0 = left;
                Charge::Accepted { reference: 0 }
            }
            None => Charge::Declined,
        }
    }

    fn refund(&mut self, _reference: u64) -> bool {
        panic!("not implemented yet") //~
    }
}
