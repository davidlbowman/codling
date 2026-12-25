use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

pub struct Node {
    pub name: Rc<str>,
    pub visible: Cell<bool>,
    children: RefCell<Vec<Rc<Node>>>,
    parent: RefCell<Weak<Node>>,
}

impl Node {
    pub fn new(name: &str) -> Rc<Self> {
        Rc::new(Self {
            name: Rc::from(name),
            visible: Cell::new(true),
            children: RefCell::default(),
            parent: RefCell::default(),
        })
    }

    pub fn add(self: &Rc<Self>, child: Rc<Node>) {
        *child.parent.borrow_mut() = Rc::downgrade(self);
        self.children.borrow_mut().push(child);
    }

    pub fn path(&self) -> String {
        match self.parent.borrow().upgrade() {
            Some(parent) => format!("{}/{}", parent.path(), self.name),
            None => self.name.to_string(),
        }
    }

    pub fn count(&self) -> usize {
        1 + self.children.borrow().iter().map(|child| child.count()).sum::<usize>()
    }
}
