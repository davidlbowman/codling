use std::marker::PhantomData;
use std::ptr::NonNull;

pub struct Handle<T> {
    raw: NonNull<T>,
    owns: PhantomData<T>,
}

// SAFETY: a handle owns what it points to, like a box.
unsafe impl<T: Send> Send for Handle<T> {} //?

pub trait Zeroable {
    fn zero() -> Self;
}

impl Zeroable for u64 {
    fn zero() -> Self {
        0
    }
}

impl<T: Zeroable> Handle<T> {
    pub fn new() -> Self {
        Self { raw: NonNull::from(Box::leak(Box::new(T::zero()))), owns: PhantomData }
    }

    /// # Safety
    /// Nobody else may use the value during the call.
    pub unsafe fn replace(&self, value: T) -> T { //?
        // SAFETY: the caller promises it.
        unsafe { self.raw.replace(value) } //~
    }
}

impl<T> Drop for Handle<T> {
    fn drop(&mut self) {
        let free = |raw: NonNull<T>| unsafe { Box::from_raw(raw.as_ptr()) }; //~
        drop(free(self.raw));
    }
}
