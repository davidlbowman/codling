use std::cell::UnsafeCell;

#[derive(Default)]
pub struct Store<T> {
    items: UnsafeCell<Vec<Box<T>>>,
}

macro_rules! items {
    ($store:expr) => {
        (unsafe { &mut *$store.items.get() }) //~
    };
}

impl<T> Store<T> {
    pub fn add(&self, item: T) -> usize {
        let items = items!(self);
        items.push(Box::new(item));
        items.len() - 1
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        items!(self).get(index).map(|item| &**item)
    }

    pub fn len(&self) -> usize {
        items!(self).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

pub fn total(store: &Store<u64>) -> u64 {
    (0..store.len()).filter_map(|index| store.get(index)).sum()
}
