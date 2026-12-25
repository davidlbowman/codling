pub struct Bitmap {
    width: usize,
    pixels: Vec<u32>,
}

#[inline]
fn mix(a: u32, b: u32) -> u32 {
    ((a & 0xfefe_fefe) >> 1) + ((b & 0xfefe_fefe) >> 1)
}

impl Bitmap {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, pixels: vec![0; width * height] }
    }

    /// Mixes `other` into this bitmap, row by row.
    pub fn blend(&mut self, other: &Bitmap) {
        assert_eq!(self.width, other.width);
        assert_eq!(self.pixels.len(), other.pixels.len());
        for index in 0..self.pixels.len() {
            // half of each color
            unsafe { //~
                let ours = self.pixels.get_unchecked_mut(index);
                *ours = mix(*ours, *other.pixels.get_unchecked(index));
            }
        }
    }

    /// # Safety
    /// `x` must be less than the width and `y` less than the height.
    pub unsafe fn pixel_unchecked(&self, x: usize, y: usize) -> u32 {
        // SAFETY: the caller promises that the pixel is inside the bitmap.
        unsafe { *self.pixels.get_unchecked(y * self.width + x) }
    }

    pub fn corner(&self) -> Option<u32> {
        (!self.pixels.is_empty()).then(|| unsafe { self.pixel_unchecked(0, 0) }) //~
    }
}
