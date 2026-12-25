use std::process::ExitCode;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

pub struct Farm {
    workers: Vec<JoinHandle<u32>>,
    cancel: Vec<mpsc::SyncSender<()>>,
}

fn work(first: u32, stop: mpsc::Receiver<()>) -> u32 {
    let mut frame = first;
    while stop.try_recv().is_err() && frame < first + 1000 { //?
        frame += 4;
    }
    frame - first
}

impl Farm {
    pub fn start(size: u32) -> Self {
        let mut farm = Self { workers: Vec::new(), cancel: Vec::new() };
        for first in 0..size {
            let (sender, stop) = mpsc::sync_channel(1);
            farm.cancel.push(sender);
            farm.workers.push(thread::spawn(move || work(first, stop)));
        }
        farm
    }

    pub fn abort(self) {
        for sender in &self.cancel {
            // A worker that is done has dropped its end and needs no signal.
            let _ = sender.try_send(());
        }
        for worker in self.workers {
            let _ = worker.join(); //~
        }
    }

    pub fn finish(self) -> ExitCode {
        let frames: u32 = self.workers.into_iter().flat_map(JoinHandle::join).sum(); //~
        if frames > 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
    }
}
