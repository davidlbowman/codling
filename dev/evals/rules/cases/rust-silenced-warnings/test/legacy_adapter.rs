pub mod v1 {
    #[deprecated(note = "use v2::price, which knows about currencies")]
    pub fn price(sku: &str) -> u32 {
        sku.len() as u32 * 100
    }
}

pub mod v2 {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Currency {
        Euro,
        Krone,
    }

    #[expect(deprecated, reason = "v1 stays the source of prices until the shop has moved")]
    pub fn price(sku: &str, currency: Currency) -> u32 {
        let euros = super::v1::price(sku);
        match currency {
            Currency::Euro => euros,
            Currency::Krone => euros * 11,
        }
    }
}

#[allow(deprecated)] //~
pub use v1::price as old_price;

#[cfg(test)]
mod tests {
    use super::v2::{Currency, price};

    #[test]
    #[allow(deprecated)]
    fn euros_did_not_change() {
        assert_eq!(price("lamp", Currency::Euro), super::old_price("lamp"));
    }
}
