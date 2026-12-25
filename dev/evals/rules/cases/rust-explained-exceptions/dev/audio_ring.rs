use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Ring {
    samples: Box<[UnsafeCell<f32>]>,
    head: AtomicUsize,
    tail: AtomicUsize,
}

// SAFETY: one thread pushes and one pops, and head and tail keep them on different cells.
unsafe impl Sync for Ring {}

impl Ring {
    pub fn new(size: usize) -> Self {
        let samples = (0..size.next_power_of_two()).map(|_| UnsafeCell::new(0.0)).collect();
        Self { samples, head: AtomicUsize::new(0), tail: AtomicUsize::new(0) }
    }

    pub fn push(&self, sample: f32) -> bool {
        let head = self.head.load(Ordering::Relaxed);
        if head - self.tail.load(Ordering::Acquire) == self.samples.len() {
            return false;
        }
        let cell = &self.samples[head & (self.samples.len() - 1)];
        // SAFETY: the reader does not touch this cell until head moves past it.
        unsafe { *cell.get() = sample };
        self.head.store(head + 1, Ordering::Release);
        true
    }

    pub fn pop(&self) -> Option<f32> {
        let tail = self.tail.load(Ordering::Relaxed);
        if tail == self.head.load(Ordering::Acquire) {
            return None;
        }
        let cell = &self.samples[tail & (self.samples.len() - 1)];
        // SAFETY: the writer does not touch this cell until tail moves past it.
        let sample = unsafe { *cell.get() };
        self.tail.store(tail + 1, Ordering::Release);
        Some(sample)
    }
}
