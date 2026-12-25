// needs: libc, nix
use nix::unistd::{ForkResult, execvp, fork as split};
use std::ffi::{CStr, CString, NulError};

pub fn quote(argument: &str) -> String {
    format!("'{}'", argument.replace('\'', r"'\''"))
}

pub fn line(program: &str, arguments: &[&str]) -> Result<CString, NulError> {
    let quoted = arguments.iter().map(|argument| quote(argument));
    let words: Vec<String> = std::iter::once(program.to_owned()).chain(quoted).collect();
    CString::new(words.join(" "))
}

pub fn system(line: &CStr) -> i32 {
    // SAFETY: the line ends with a zero.
    unsafe { libc::system(line.as_ptr()) } //~
}

pub fn launch(program: &CStr) -> nix::Result<i32> {
    // SAFETY: the child does nothing but start the other program.
    match unsafe { split()? } { //?
        ForkResult::Parent { child } => Ok(child.as_raw()),
        ForkResult::Child => execvp(program, &[program]).map(|never| match never {}), //~
    }
}
