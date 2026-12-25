use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};

pub enum Status {
    Done(u32),
    Failed(u32, std::io::Error),
}

pub struct Job {
    pub id: u32,
    pub spool: PathBuf,
}

pub fn run(jobs: Receiver<Job>, status: Sender<Status>) {
    for job in jobs {
        let result = fs::read(&job.spool);
        let report = match result {
            Ok(bytes) if !bytes.is_empty() => Status::Done(job.id),
            Ok(_) => Status::Done(0),
            Err(error) => Status::Failed(job.id, error),
        };
        // The window that listens may already be closed, and then nobody wants to know.
        let _ = status.send(report);

        // The spool directory is wiped at boot, so a file left behind is harmless.
        fs::remove_file(&job.spool).ok();
    }
}
