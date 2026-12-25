use std::cell::RefCell;
use std::sync::{Arc, Mutex, RwLock};

pub struct Connection {
    pub id: u32,
}

#[derive(Clone)]
pub struct Pool {
    idle: Arc<Mutex<RefCell<Vec<Connection>>>>, //~
    names: Arc<RwLock<Mutex<Vec<String>>>>, //~
    limit: Arc<Mutex<usize>>,
}

impl Pool {
    pub fn take(&self) -> Option<Connection> {
        self.idle.lock().unwrap().borrow_mut().pop()
    }

    pub fn give_back(&self, connection: Connection) {
        let idle = self.idle.lock().unwrap();
        if idle.borrow().len() < *self.limit.lock().unwrap() {
            idle.borrow_mut().push(connection);
        }
    }

    pub fn rename(&self, index: usize, name: &str) {
        let names = self.names.read().unwrap();
        names.lock().unwrap()[index] = name.to_owned();
    }
}
