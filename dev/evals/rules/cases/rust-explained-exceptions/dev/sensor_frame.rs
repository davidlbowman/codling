#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frame {
    pub id: u32,
    pub temperature: f32,
    pub humidity: f32,
}

#[allow(dead_code)] //~
const LEGACY_FRAME_SIZE: usize = 8;

impl Frame {
    pub fn as_bytes(&self) -> &[u8] {
        let start = std::ptr::from_ref(self).cast::<u8>();
        unsafe { std::slice::from_raw_parts(start, size_of::<Self>()) } //~
    }

    pub fn read(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < size_of::<Self>() {
            return None;
        }
        // SAFETY: the length was checked above, every bit pattern is a valid Frame, and
        // read_unaligned does not care where the bytes start.
        Some(unsafe { bytes.as_ptr().cast::<Self>().read_unaligned() })
    }

    pub fn average(frames: &[Self]) -> f32 {
        frames.iter().map(|f| f.temperature).sum::<f32>() / frames.len().max(1) as f32
    }
}
