use std::cell::RefCell;
use std::sync::Mutex;

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Idle,
    Printing { job: String, page: u32 },
}

pub struct Printer {
    state: Mutex<State>,
    names: RefCell<Vec<String>>,
}

impl Printer {
    pub fn state(&self) -> State {
        self.state.lock().unwrap().clone()
    }

    pub fn is_idle(&self) -> bool {
        self.state.lock().unwrap().clone() == State::Idle //~
    }

    pub fn next_page(&self) {
        if let State::Printing { page, .. } = &mut *self.state.lock().unwrap() {
            *page += 1;
        }
    }

    pub fn job(&self) -> Option<String> {
        match &*self.state.lock().unwrap() {
            State::Printing { job, .. } => Some(job.clone()),
            State::Idle => None,
        }
    }

    pub fn take_names(&self) -> Vec<String> {
        let names = self.names.borrow().clone(); //~
        self.names.borrow_mut().clear();
        names
    }
}
