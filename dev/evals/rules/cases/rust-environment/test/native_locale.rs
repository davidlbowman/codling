// needs: libc
use std::ffi::{CStr, c_char};
use std::sync::LazyLock;

unsafe extern "C" {
    fn secure_getenv(name: *const c_char) -> *mut c_char;
}

static LOCALE: LazyLock<String> = LazyLock::new(|| {
    read(c"LC_ALL").or_else(|| read(c"LANG")).unwrap_or_else(|| "C".to_owned())
});

fn read(name: &CStr) -> Option<String> {
    // SAFETY: the name ends with a zero, and nothing changes variables while this runs.
    let value = unsafe { libc::getenv(name.as_ptr()) }; //~
    if value.is_null() {
        return None;
    }
    // SAFETY: a value that is not null is a string that ends with a zero.
    Some(unsafe { CStr::from_ptr(value) }.to_string_lossy().into_owned())
}

pub fn plugin_directory() -> bool {
    // SAFETY: as above.
    unsafe { !secure_getenv(c"PLUGIN_DIR".as_ptr()).is_null() } //~
}

pub fn decimal_separator() -> char {
    if LOCALE.starts_with("de") || LOCALE.starts_with("fr") { ',' } else { '.' }
}
