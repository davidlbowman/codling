/// Text of at most `N` bytes that lives on the stack.
#[derive(Clone, Copy)]
pub struct FixedText<const N: usize> {
    bytes: [u8; N],
    length: usize,
}

impl<const N: usize> FixedText<N> {
    pub fn new(text: &str) -> Option<Self> {
        let mut bytes = [0; N];
        bytes.get_mut(..text.len())?.copy_from_slice(text.as_bytes());
        Some(Self { bytes, length: text.len() })
    }

    pub fn as_str(&self) -> &str {
        let used = &self.bytes[..self.length];
        // SAFETY: new copies a whole str, and nothing changes the bytes afterwards.
        unsafe { str::from_utf8_unchecked(used) }
    }

    #[expect(clippy::len_without_is_empty, reason = "an empty label is never made")]
    pub fn len(&self) -> usize {
        self.length
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::indexing_slicing)]

    use super::*;

    #[test]
    fn too_long() {
        assert!(FixedText::<3>::new("four").is_none());
    }

    #[test]
    fn keeps_the_text() {
        let label = FixedText::<8>::new("lamp").unwrap();
        let first = unsafe { *label.bytes.as_ptr() };
        assert_eq!((label.as_str(), first), ("lamp", b'l'));
    }
}
