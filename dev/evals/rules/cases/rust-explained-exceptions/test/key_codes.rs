#[rustfmt::skip]
#[allow(missing_docs, clippy::zero_prefixed_literal)] //~
pub mod codes {
    pub const ESCAPE: u16 = 001;
    pub const ENTER:  u16 = 028;
    pub const SPACE:  u16 = 057;
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Base,
    Shift,
    Symbols,
}

impl Layer {
    pub fn from_index(index: u8) -> Option<Self> {
        if index > Self::Symbols as u8 {
            return None;
        }
        let layer = unsafe { std::mem::transmute::<u8, Self>(index) }; //~
        Some(layer)
    }

    pub fn next(self) -> Self {
        let next = (self as u8 + 1) % 3;
        // SAFETY: the remainder is 0, 1 or 2, and each of them is a layer.
        unsafe { std::mem::transmute(next) }
    }
}

pub fn is_modifier(code: u16) -> bool {
    !matches!(code, codes::ESCAPE | codes::ENTER | codes::SPACE)
}
