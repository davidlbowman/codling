use std::collections::HashMap;
use std::sync::{Arc, Mutex};

macro_rules! shared {
    ($value:expr) => {
        Arc::new(Mutex::new($value))
    };
}

pub struct Bitmap {
    pub width: u32,
    pub bytes: Vec<u8>,
}

pub fn load_all(names: &[&str], read: impl Fn(&str) -> Vec<u8> + Sync) -> usize {
    let cache = shared!(HashMap::new());
    let total = shared!(Mutex::new(0)); //~
    std::thread::scope(|scope| {
        for name in names {
            let (cache, total, read) = (Arc::clone(&cache), Arc::clone(&total), &read);
            scope.spawn(move || {
                let bitmap = Arc::new(Bitmap { width: 8, bytes: read(name) });
                *total.lock().unwrap().lock().unwrap() += bitmap.bytes.len();
                cache.lock().unwrap().insert(name.to_string(), bitmap);
            });
        }
    });
    let count = *total.lock().unwrap().get_mut().unwrap();
    count / cache.lock().unwrap().len().max(1)
}
