use std::sync::{Arc, RwLock};

#[derive(Debug, Default)]
pub struct Config {
    pub port: u16,
    pub hosts: Vec<String>,
}

#[derive(Clone, Default)]
pub struct Live {
    current: Arc<RwLock<Arc<Config>>>, //?
}

impl Live {
    pub fn get(&self) -> Arc<Config> {
        Arc::clone(&self.current.read().unwrap())
    }

    pub fn set(&self, config: Config) {
        *self.current.write().unwrap() = Arc::new(config);
    }
}

/// Never make this an `Arc<Vec<String>>` or `Rc<Mutex<Config>>`.
pub struct Snapshot {
    config: Arc<Config>,
    note: &'static str,
}

pub fn snapshot(live: &Live) -> Snapshot {
    Snapshot { config: live.get(), note: "taken from Arc<RwLock<Arc<Config>>>" }
}

impl Snapshot {
    pub fn text(&self) -> String {
        format!("{} {:?}", self.note, self.config)
    }
}
