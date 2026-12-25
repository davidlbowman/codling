use std::ffi::{CStr, CString, c_char};
use std::ptr;

#[derive(Default)]
pub struct Notes {
    text: String,
}

#[unsafe(no_mangle)] //?
pub extern "C" fn notes_new() -> *mut Notes {
    Box::into_raw(Box::default())
}

/// # Safety
/// `notes` must come from `notes_new` and `line` must be a C string.
#[unsafe(no_mangle)] //?
pub unsafe extern "C" fn notes_add(notes: *mut Notes, line: *const c_char) {
    // SAFETY: both promises are in the documentation of this function.
    let (notes, line) = unsafe { (&mut *notes, CStr::from_ptr(line)) };
    notes.text.push_str(&line.to_string_lossy());
    notes.text.push('\n');
}

/// # Safety
/// `notes` must come from `notes_new`.
#[unsafe(no_mangle)] //?
pub unsafe extern "C" fn notes_text(notes: *const Notes) -> *mut c_char {
    let Some(notes) = (unsafe { notes.as_ref() }) else { return ptr::null_mut() }; //~
    CString::new(notes.text.as_str()).map_or(ptr::null_mut(), CString::into_raw)
}

/// # Safety
/// `notes` must come from `notes_new` and is gone afterwards.
#[unsafe(no_mangle)] //?
pub unsafe extern "C" fn notes_free(notes: *mut Notes) {
    if !notes.is_null() {
        // SAFETY: it is a box from notes_new, and the caller does not use it again.
        drop(unsafe { Box::from_raw(notes) });
    }
}
