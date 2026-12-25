// needs: bytes
use bytes::{Buf, Bytes};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pixel {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl From<[u8; 3]> for Pixel {
    fn from([red, green, blue]: [u8; 3]) -> Self {
        Self { red, green, blue }
    }
}

/// Reads pixels one by one. A cast of the whole buffer would be unsafe, and it is not faster.
pub fn pixels(mut data: Bytes) -> Vec<Pixel> {
    let mut out = Vec::with_capacity(data.len() / 3);
    while data.remaining() >= 3 {
        out.push(Pixel::from([data.get_u8(), data.get_u8(), data.get_u8()]));
    }
    out
}

pub fn brightest(pixels: &[Pixel]) -> Option<Pixel> {
    let light = |p: &&Pixel| u16::from(p.red) + u16::from(p.green) + u16::from(p.blue);
    pixels.iter().max_by_key(light).copied()
}
