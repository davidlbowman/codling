// needs: ctrlc
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Default)]
pub struct Interrupts(Arc<AtomicU32>);

impl Interrupts {
    pub fn listen(&self) -> Result<(), ctrlc::Error> {
        let count = Arc::clone(&self.0);
        ctrlc::set_handler(move || {
            if count.fetch_add(1, Ordering::SeqCst) > 0 {
                std::process::exit(130); //~
            }
        })
    }

    pub fn requested(&self) -> bool {
        self.0.load(Ordering::SeqCst) > 0
    }
}

pub fn render(frames: u32, interrupts: &Interrupts) -> Result<u32, u32> {
    for frame in 0..frames {
        if interrupts.requested() {
            return Err(frame);
        }
    }
    Ok(frames)
}
