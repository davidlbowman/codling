use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct Poster {
    pub title: String,
    pub copies: u32,
}

#[derive(Default)]
pub struct Shop {
    queue: VecDeque<Poster>,
    pub printed: u32,
}

impl Shop {
    pub fn order(&mut self, title: &str, copies: u32) {
        self.queue.push_back(Poster { title: title.to_owned(), copies });
    }

    pub fn print(&mut self) -> Option<Poster> {
        let poster = self.queue.pop_front()?;
        self.printed += poster.copies;
        Some(poster)
    }

    pub fn println(&mut self, line: &str) {
        self.order(line, 1);
    }
}

pub fn work(shop: &mut Shop) -> Vec<String> {
    shop.println("Open today");
    let mut done = Vec::new();
    while let Some(poster) = shop.print() {
        done.push(format!("printed {} x {}", poster.copies, poster.title));
    }
    done
}

pub const LESSON: &str = r#"fn main() { println!("Hello"); }"#;
