use std::collections::HashMap;

pub struct Connection {
    from: String,
    to: String,
    open: bool,
}

impl Connection {
    pub fn open(from: &str, to: &str) -> Self {
        Self { from: from.to_owned(), to: to.to_owned(), open: true }
    }

    pub fn close(&mut self) {
        self.open = false;
    }
}

#[derive(Default)]
pub struct Pool {
    lines: HashMap<u8, Connection>,
}

impl Pool {
    pub fn begin(&mut self, line: u8, from: &str, to: &str) -> bool {
        if self.lines.get(&line).is_some_and(|call| call.open) {
            return false;
        }
        self.lines.insert(line, Connection::open(from, to));
        true
    }

    pub fn end(&mut self, line: u8) {
        if let Some(call) = self.lines.get_mut(&line) {
            call.close();
        }
    }

    pub fn select(&self, person: &str) -> impl Iterator<Item = &Connection> {
        self.lines.values().filter(move |call| call.from == person || call.to == person)
    }
}
