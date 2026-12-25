use std::collections::HashMap;
use std::time::{Duration, Instant};

pub type Id = u128; //~

pub(crate) struct Session {
    pub user: String, //~
    pub(crate) started: Instant,
}

#[derive(Default)]
pub(crate) struct Sessions {
    open: HashMap<Id, Session>,
}

impl Sessions {
    pub(crate) fn start(&mut self, id: Id, user: String) {
        self.open.insert(id, Session { user, started: Instant::now() });
    }

    pub(crate) fn sweep(&mut self, limit: Duration) {
        self.open.retain(|_, session| session.started.elapsed() < limit);
    }

    pub fn user(&self, id: Id) -> Option<&str> { //~
        self.open.get(&id).map(|session| session.user.as_str())
    }
}

pub static VERSION: &str = "2"; //~
