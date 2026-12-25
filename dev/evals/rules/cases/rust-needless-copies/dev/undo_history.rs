use std::mem;

#[derive(Clone, Default, PartialEq)]
pub struct Document {
    pub text: String,
    pub cursor: usize,
}

#[derive(Default)]
pub struct Editor {
    current: Document,
    undo: Vec<Document>,
}

impl Editor {
    pub fn insert(&mut self, text: &str) {
        self.undo.push(self.current.clone());
        self.current.text.insert_str(self.current.cursor, text);
        self.current.cursor += text.len();
    }

    pub fn undo(&mut self) -> Option<Document> {
        let previous = self.undo.pop()?;
        Some(mem::replace(&mut self.current, previous))
    }

    pub fn snapshot(&self) -> Document {
        self.current.clone()
    }

    pub fn text(&self) -> String {
        self.current.text.to_string()
    }
}
