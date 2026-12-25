use std::cell::RefCell;
use std::rc::Rc;

type Listener<T> = Rc<dyn Fn(&T)>;

pub struct Observable<T> {
    value: Rc<RefCell<T>>,
    listeners: Rc<RefCell<Vec<Listener<T>>>>,
}

impl<T> Clone for Observable<T> {
    fn clone(&self) -> Self {
        Self { value: Rc::clone(&self.value), listeners: Rc::clone(&self.listeners) }
    }
}

impl<T> Observable<T> {
    pub fn new(value: T) -> Self {
        Self { value: Rc::new(RefCell::new(value)), listeners: Rc::default() }
    }

    pub fn listen(&self, listener: impl Fn(&T) + 'static) {
        self.listeners.borrow_mut().push(Rc::new(listener));
    }

    pub fn set(&self, value: T) {
        *self.value.borrow_mut() = value;
        let listeners = self.listeners.borrow().clone();
        for listener in &listeners {
            listener(&self.value.borrow());
        }
    }
}
