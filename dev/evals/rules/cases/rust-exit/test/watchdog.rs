// needs: nix, signal-hook
use nix::sys::signal::{self, Signal};
use nix::unistd::Pid;
use signal_hook::low_level;
use std::time::Duration;

pub struct Watchdog {
    pub limit: Duration,
    pub silent_for: Duration,
}

impl Watchdog {
    pub fn beat(&mut self) {
        self.silent_for = Duration::ZERO;
    }

    pub fn pass(&mut self, time: Duration) {
        self.silent_for += time;
        if self.silent_for > self.limit * 2 {
            low_level::abort(); //~
        } else if self.silent_for > self.limit {
            low_level::exit(75); //~
        }
    }
}

pub fn stop_worker(worker: i32) -> nix::Result<()> {
    signal::kill(Pid::from_raw(worker), Signal::SIGTERM)
}

pub fn die_with(reason: Signal) -> nix::Result<()> {
    signal::raise(reason) //~
}
