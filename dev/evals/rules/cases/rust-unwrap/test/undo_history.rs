use std::sync::{Arc, LockResult, Mutex, PoisonError, RwLock, RwLockReadGuard};

type Shared<T> = Arc<RwLock<T>>;

pub struct History {
    text: Shared<String>,
    undo: Mutex<Vec<String>>,
}

fn guard<T>(result: LockResult<T>) -> T {
    result.unwrap()
}

impl History {
    pub fn new(text: &str) -> Self {
        Self { text: Arc::new(RwLock::new(text.to_owned())), undo: Mutex::default() }
    }

    pub fn text(&self) -> RwLockReadGuard<'_, String> {
        guard(self.text.read())
    }

    pub fn edit(&self, change: impl FnOnce(&mut String)) {
        let undo = &mut *self.undo.lock().unwrap_or_else(PoisonError::into_inner);
        let mut text = self
            .text
            .write()
            .unwrap();
        undo.push(text.clone());
        change(&mut text);
    }

    pub fn undo(&self) -> bool {
        let before = self.undo.lock().unwrap().pop();
        before.map(|text| *self.text.write().unwrap() = text).is_some()
    }
}
