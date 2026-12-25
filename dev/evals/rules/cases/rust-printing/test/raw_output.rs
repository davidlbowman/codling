// needs: libc
use std::ffi::CStr;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::FromRawFd;

/// Used where memory may not be allocated, such as in a signal handler.
pub fn last_words(message: &CStr) {
    let bytes = message.to_bytes();
    // SAFETY: the pointer and the length belong to the same string.
    unsafe { libc::write(libc::STDERR_FILENO, bytes.as_ptr().cast(), bytes.len()) }; //~
}

pub fn banner(version: u32) {
    // SAFETY: the format has one number and gets one number.
    unsafe { libc::printf(c"engine %u\n".as_ptr(), version) }; //~
}

pub fn pass_on(mut input: impl Read) -> io::Result<u64> {
    io::copy(&mut input, &mut io::stdout()) //~
}

pub fn third_stream() -> File {
    // SAFETY: the parent opens number 3 for us, and nobody else uses it.
    unsafe { File::from_raw_fd(3) }
}

pub fn answer(mut stream: File, text: &str) -> io::Result<()> {
    stream.write_all(text.as_bytes())
}
