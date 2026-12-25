use std::fmt::Debug;

/// Something the user did in the editor.
pub trait Command: Debug {
    fn status(&self) -> String;
    fn exec(&mut self, text: &mut String);
    fn undo(&mut self, text: &mut String);
}

#[derive(Debug)]
pub struct Insert {
    at: usize,
    what: String,
}

impl Command for Insert {
    fn status(&self) -> String {
        format!("insert {} characters", self.what.chars().count())
    }

    fn exec(&mut self, text: &mut String) {
        self.at = self.at.min(text.len());
        text.insert_str(self.at, &self.what);
    }

    fn undo(&mut self, text: &mut String) {
        text.replace_range(self.at..self.at + self.what.len(), "");
    }
}

#[derive(Default)]
pub struct Process {
    done: Vec<Box<dyn Command>>,
}

impl Process {
    pub fn spawn(&mut self, mut command: Box<dyn Command>, text: &mut String) -> String {
        command.exec(text);
        let status = command.status();
        self.done.push(command);
        status
    }

    pub fn undo(&mut self, text: &mut String) -> bool {
        self.done.pop().map(|mut command| command.undo(text)).is_some()
    }
}

pub fn insert(at: usize, what: &str) -> Box<dyn Command> {
    Box::new(Insert { at, what: what.to_owned() })
}
