use std::ops::Index;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Key(u32);

pub(crate) struct Arena<T> {
    items: Vec<T>,
}

impl<T> Arena<T> {
    pub(crate) const fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub(crate) fn add(&mut self, item: T) -> Key {
        self.items.push(item);
        Key(self.items.len() as u32 - 1)
    }

    pub const unsafe fn first_unchecked(&self) -> *const T { //~
        self.items.as_ptr()
    }
}

impl<T> Index<Key> for Arena<T> {
    type Output = T;

    fn index(&self, key: Key) -> &T {
        &self.items[key.0 as usize]
    }
}

pub union Bits { //~
    pub float: f32, //~
    pub whole: u32, //~
}
