use std::ptr;

pub struct Node<T> {
    value: T,
    next: *mut Node<T>,
}

pub struct Stack<T> {
    top: *mut Node<T>,
}

impl<T> Stack<T> {
    pub const fn new() -> Self {
        Self { top: ptr::null_mut() }
    }

    pub fn push(&mut self, value: T) {
        self.top = Box::into_raw(Box::new(Node { value, next: self.top }));
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.top.is_null() {
            return None;
        }
        let node = *unsafe { Box::from_raw(self.top) }; //~
        self.top = node.next;
        Some(node.value)
    }

    pub fn peek(&self) -> Option<&T> {
        unsafe { self.top.as_ref() }.map(|node| &node.value) //~
    }
}

impl<T> Drop for Stack<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}
