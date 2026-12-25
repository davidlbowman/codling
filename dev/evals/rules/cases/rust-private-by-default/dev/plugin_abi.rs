use std::ffi::{CStr, c_char, c_int};

#[repr(C)]
struct Info {
    version: c_int,
    size: usize,
}

#[unsafe(no_mangle)]
pub extern "C" fn plugin_version() -> c_int {
    describe().version
}

/// # Safety
/// `name` has to be a text that ends with a zero byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn plugin_accepts(name: *const c_char) -> bool {
    // SAFETY: the caller promises that the text ends.
    let name = unsafe { CStr::from_ptr(name) };
    name.to_bytes().starts_with(b"audio/")
}

fn describe() -> Info {
    Info { version: 3, size: size_of::<Info>() }
}

pub(crate) fn info_size() -> usize {
    describe().size
}
