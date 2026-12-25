/// Same numbers for the same place, though it looks random.
const fn noise(x: u32, y: u32) -> u32 {
    let mut value = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263);
    value = (value ^ (value >> 13)).wrapping_mul(1_274_126_177);
    value ^ (value >> 16)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ground {
    Water,
    Grass,
    Rock,
}

pub fn ground(x: u32, y: u32) -> Ground {
    match noise(x, y) % 10 {
        0..=2 => Ground::Water,
        3..=7 => Ground::Grass,
        _ => Ground::Rock,
    }
}

pub fn map(width: u32, height: u32) -> Vec<Vec<Ground>> {
    (0..height).map(|y| (0..width).map(|x| ground(x, y)).collect()).collect()
}

pub fn describe(random: &[Ground]) -> String {
    let water = random.iter().filter(|ground| **ground == Ground::Water).count();
    format!("rand::random gave {water} lakes")
}
