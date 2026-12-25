use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, RwLock};

#[derive(Default)]
pub struct Board {
    tasks: Vec<String>,
}

fn board() -> &'static Mutex<RwLock<Board>> { //~
    static BOARD: OnceLock<Mutex<RwLock<Board>>> = OnceLock::new(); //~
    BOARD.get_or_init(Mutex::default)
}

fn open() -> MutexGuard<'static, RwLock<Board>> { //?
    board().lock().unwrap()
}

pub fn add(task: &str) {
    open().write().unwrap().tasks.push(task.to_owned());
}

pub fn first() -> Option<String> {
    open().read().unwrap().tasks.first().cloned()
}

thread_local! {
    static DRAFT: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn publish(target: &Arc<Mutex<Board>>) {
    let draft = DRAFT.take();
    target.lock().unwrap().tasks.push(draft);
}
