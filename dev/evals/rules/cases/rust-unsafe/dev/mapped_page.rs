// in home
use std::alloc::{Layout, alloc_zeroed, dealloc, handle_alloc_error};
use std::ops::Deref;
use std::ptr::NonNull;

const LAYOUT: Layout = Layout::new::<Aligned>();

#[repr(align(4096))]
struct Aligned([u8; 4096]);

pub struct Page {
    start: NonNull<Aligned>,
}

impl Page {
    pub fn new() -> Self {
        // SAFETY: a page is not empty.
        let start = unsafe { alloc_zeroed(LAYOUT) }.cast();
        Self { start: NonNull::new(start).unwrap_or_else(|| handle_alloc_error(LAYOUT)) }
    }

    pub fn fill(&mut self, byte: u8) {
        // SAFETY: we own the page, and it was zeroed when we made it.
        unsafe { self.start.as_mut() }.0.fill(byte);
    }
}

impl Deref for Page {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        // SAFETY: as in fill, and nobody writes while it is borrowed.
        &unsafe { self.start.as_ref() }.0
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        // SAFETY: it comes from alloc_zeroed with the same layout.
        unsafe { dealloc(self.start.as_ptr().cast(), LAYOUT) };
    }
}
