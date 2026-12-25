// needs: libc
use std::mem::MaybeUninit;

const NANOS: i64 = 1_000_000_000;

pub fn monotonic_nanos() -> i64 {
    let mut spec = MaybeUninit::<libc::timespec>::zeroed();
    // SAFETY: the pointer is valid for writes and the struct starts zeroed.
    unsafe {
        libc::clock_gettime(libc::CLOCK_MONOTONIC, spec.as_mut_ptr()); //~
        let spec = spec.assume_init();
        spec.tv_sec * NANOS + spec.tv_nsec
    }
}

pub fn wait_for_frame(previous: i64, frame: i64) -> i64 {
    let left = previous + frame - monotonic_nanos();
    if left > 0 {
        let request = libc::timespec { tv_sec: left / NANOS, tv_nsec: left % NANOS };
        // SAFETY: both pointers are valid, the second may be null.
        unsafe { libc::nanosleep(&request, std::ptr::null_mut()) }; //~
    }
    previous + frame
}
