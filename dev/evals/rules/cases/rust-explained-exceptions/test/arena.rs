use std::alloc::{Layout, alloc, dealloc, handle_alloc_error};
use std::ptr::NonNull;

pub struct Block {
    start: NonNull<u8>,
    layout: Layout,
    used: usize,
}

impl Block {
    pub fn new(size: usize) -> Self {
        let layout = Layout::array::<u8>(size.max(1)).expect("a block is far smaller than isize::MAX");
        // SAFETY: the size is at least one byte.
        let start = unsafe { alloc(layout) };
        let start = NonNull::new(start).unwrap_or_else(|| handle_alloc_error(layout));
        Self { start, layout, used: 0 }
    }

    pub fn take(&mut self, size: usize) -> Option<NonNull<u8>> {
        let end = self.used.checked_add(size)?;
        if end > self.layout.size() {
            return None;
        }
        let pointer = unsafe { self.start.add(self.used) }; //~
        self.used = end;
        Some(pointer)
    }
}

impl Drop for Block {
    fn drop(&mut self) {
        unsafe { //~
            dealloc(self.start.as_ptr(), self.layout);
        }
    }
}
