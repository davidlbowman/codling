use std::mem::MaybeUninit;

pub const HEADER: usize = 16;

macro_rules! read_int {
    ($bytes:expr, $at:expr, $kind:ty) => {{
        let bytes: &[u8] = &$bytes[$at..$at + size_of::<$kind>()];
        unsafe { bytes.as_ptr().cast::<$kind>().read_unaligned() } //~
    }};
}

#[derive(Debug, PartialEq)]
pub struct Header {
    pub kind: u16,
    pub length: u32,
    pub stamp: u64,
}

pub fn header(packet: &[u8; HEADER]) -> Header {
    Header {
        kind: read_int!(packet, 0, u16),
        length: read_int!(packet, 4, u32),
        stamp: read_int!(packet, 8, u64),
    }
}

pub fn blank() -> [u8; HEADER] {
    let buffer = MaybeUninit::<[u8; HEADER]>::zeroed();
    /* SAFETY: zero is a valid byte, so an array of zeros is a valid array. */
    unsafe { buffer.assume_init() }
}

pub fn split(stream: &[u8]) -> Option<(&[u8; HEADER], &[u8])> {
    stream.split_first_chunk::<HEADER>()
}
