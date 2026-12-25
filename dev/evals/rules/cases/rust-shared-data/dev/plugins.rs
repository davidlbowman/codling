use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub trait Plugin: Send + Sync {
    fn run(&self, input: &str) -> String;
}

type Shared<T> = Arc<T>;
type Slot = Shared<Box<dyn Plugin>>; //~

pub struct Registry {
    plugins: HashMap<String, Slot>,
    fallback: Arc<dyn Plugin>,
    log: Shared<Mutex<Vec<String>>>,
}

impl Registry {
    pub fn add(&mut self, name: &str, plugin: impl Plugin + 'static) {
        self.plugins.insert(name.to_owned(), Shared::new(Box::new(plugin))); //?
    }

    pub fn run(&self, name: &str, input: &str) -> String {
        self.log.lock().unwrap().push(name.to_owned());
        match self.plugins.get(name) {
            Some(plugin) => plugin.run(input),
            None => self.fallback.run(input),
        }
    }
}
