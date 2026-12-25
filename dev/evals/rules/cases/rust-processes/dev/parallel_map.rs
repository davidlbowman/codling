use std::sync::mpsc;
use std::thread::{self, Builder};

pub struct Workers {
    pub count: usize,
}

impl Workers {
    /// Used to be one `Command::new("worker").spawn()` for each chunk.
    pub fn map<T, R>(&self, items: Vec<T>, work: impl Fn(T) -> R + Sync) -> Vec<R>
    where
        T: Send,
        R: Send,
    {
        let size = items.len().div_ceil(self.count.max(1)).max(1);
        let mut chunks: Vec<Vec<T>> = Vec::new();
        for item in items {
            match chunks.last_mut() {
                Some(chunk) if chunk.len() < size => chunk.push(item),
                _ => chunks.push(vec![item]),
            }
        }
        let work = &work;
        thread::scope(|scope| {
            let running: Vec<_> = chunks
                .into_iter()
                .map(|chunk| scope.spawn(move || chunk.into_iter().map(work).collect::<Vec<_>>()))
                .collect();
            running.into_iter().filter_map(|thread| thread.join().ok()).flatten().collect()
        })
    }
}

pub fn background(work: impl FnOnce() + Send + 'static) -> std::io::Result<mpsc::Receiver<()>> {
    let (done, finished) = mpsc::channel();
    Builder::new().name("background".to_owned()).spawn(move || {
        work();
        drop(done.send(()));
    })?;
    Ok(finished)
}
