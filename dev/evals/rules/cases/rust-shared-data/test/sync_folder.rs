use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

pub struct Folder {
    root: Arc<Path>,
    changed: Arc<Mutex<Vec<String>>>,
    busy: Arc<AtomicBool>,
}

impl Folder {
    pub fn new(root: &Path) -> Self {
        Self { root: Arc::from(root), changed: Arc::default(), busy: Arc::new(AtomicBool::new(false)) }
    }

    pub fn mark(&self, name: &str) {
        self.changed.lock().unwrap().push(format!("{}/{name}", self.root.display()));
    }

    pub fn is_busy(&self) -> bool {
        self.busy.load(std::sync::atomic::Ordering::Acquire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks() {
        let seen: Arc<Mutex<Mutex<Vec<String>>>> = Arc::default();
        let folder = Folder::new(Path::new("/tmp"));
        folder.mark("a");
        seen.lock().unwrap().lock().unwrap().append(&mut folder.changed.lock().unwrap());
        assert!(!folder.is_busy());
    }
}
