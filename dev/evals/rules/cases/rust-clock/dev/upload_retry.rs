use std::io;
use std::thread as worker;
use std::time::{Duration, Instant as Tick};

pub struct Backoff {
    pub first: Duration,
    pub give_up_after: Duration,
}

pub fn upload_with_retry<F>(backoff: &Backoff, mut upload: F) -> io::Result<u64>
where
    F: FnMut() -> io::Result<u64>,
{
    let started = Tick::now(); //~
    let mut wait = backoff.first;
    loop {
        match upload() {
            Ok(bytes) => return Ok(bytes),
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => return Err(e),
            Err(e) => {
                if Tick::now().duration_since(started) > backoff.give_up_after { //~
                    return Err(e);
                }
            }
        }
        worker::sleep(wait); //~
        wait = wait.saturating_mul(2);
    }
}
