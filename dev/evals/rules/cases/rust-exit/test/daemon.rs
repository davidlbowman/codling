// needs: libc
use std::io;

pub enum Fork {
    Parent(i32),
    Child,
}

pub fn detach() -> io::Result<()> {
    // SAFETY: called before any threads are started.
    match unsafe { libc::fork() } {
        -1 => return Err(io::Error::last_os_error()),
        0 => {}
        // SAFETY: the parent has nothing to clean up.
        _ => unsafe { libc::_exit(0) }, //~
    }
    // SAFETY: has no conditions.
    if unsafe { libc::setsid() } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub fn stop_self() -> bool {
    // SAFETY: a process may always send signals to itself.
    unsafe { libc::kill(libc::getpid(), libc::SIGKILL) == 0 } //~
}

pub fn is_running(pid: i32) -> bool {
    // SAFETY: signal 0 only checks whether the process exists.
    unsafe { libc::kill(pid, 0) == 0 }
}
