use std::ffi::{CStr, c_char, c_int};

unsafe extern "C" { //?
    fn gethostname(name: *mut c_char, length: usize) -> c_int;
    safe fn getppid() -> c_int;
}

pub fn host_name() -> Option<String> {
    let mut buffer = [0 as c_char; 256];
    let status = unsafe { gethostname(buffer.as_mut_ptr(), buffer.len() - 1) }; //~
    if status != 0 {
        return None;
    }
    let name = unsafe { CStr::from_ptr(buffer.as_ptr()) }; //~
    name.to_str().ok().map(str::to_owned)
}

pub fn parent() -> i32 {
    getppid()
}

pub fn label() -> String {
    match host_name() {
        Some(name) => format!("{name} (started by {})", parent()),
        None => format!("unknown host (started by {})", parent()),
    }
}
