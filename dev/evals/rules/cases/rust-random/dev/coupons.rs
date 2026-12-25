// needs: rand
use rand::Rng;
use std::collections::BTreeSet;

const LETTERS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

pub struct Coupon {
    pub code: String,
    pub percent: u8,
}

pub fn create(percent: u8) -> Coupon {
    let mut rng = rand::rng(); //~
    let code = (0..8)
        .map(|_| char::from(LETTERS[rng.random_range(0..LETTERS.len())])) //~
        .collect();
    Coupon { code, percent }
}

pub fn unique(coupons: &[Coupon]) -> bool {
    let codes: BTreeSet<&str> = coupons.iter().map(|coupon| coupon.code.as_str()).collect();
    codes.len() == coupons.len()
}

pub fn apply(coupon: &Coupon, cents: u64) -> u64 {
    cents - cents * u64::from(coupon.percent.min(100)) / 100
}
