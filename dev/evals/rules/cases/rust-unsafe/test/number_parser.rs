#[derive(Debug, PartialEq, Eq)]
pub struct Digits<'a>(&'a [u8]);

impl<'a> Digits<'a> {
    pub fn new(text: &'a str) -> Option<Self> {
        let bytes = text.as_bytes();
        (!bytes.is_empty() && bytes.iter().all(u8::is_ascii_digit)).then_some(Self(bytes))
    }

    pub fn as_str(&self) -> &'a str {
        unsafe { std::str::from_utf8_unchecked(self.0) } //~
    }

    pub fn value(&self) -> Option<u64> {
        self.0.iter().try_fold(0u64, |value, digit| {
            value.checked_mul(10)?.checked_add(u64::from(digit - b'0'))
        })
    }

    pub const fn first(&self) -> u8 {
        match self.0 {
            [first, ..] => *first,
            // SAFETY: new refuses an empty text.
            [] => unsafe { std::hint::unreachable_unchecked() }, //~
        }
    }
}
