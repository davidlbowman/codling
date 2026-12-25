use std::{dbg, todo as pending}; //?

pub struct Gray {
    pub width: usize,
    pub pixels: Vec<u8>,
}

pub type Filter = fn(&Gray) -> Gray;

pub fn invert(image: &Gray) -> Gray {
    Gray { width: image.width, pixels: image.pixels.iter().map(|p| 255 - p).collect() }
}

pub fn threshold(image: &Gray) -> Gray {
    let average = image.pixels.iter().map(|p| u32::from(*p)).sum::<u32>()
        / image.pixels.len().max(1) as u32;
    let pixels = image
        .pixels
        .iter()
        .map(|p| if u32::from(*p) > dbg!(average) { 255 } else { 0 }) //~
        .collect();
    Gray { width: image.width, pixels }
}

pub fn by_name(name: &str) -> Option<Filter> {
    Some(match name {
        "invert" => invert,
        "threshold" => threshold,
        "blur" => |_| pending!(), //~
        _ => return None,
    })
}
