use std::sync::Arc;
use std::thread;

pub struct Dictionary {
    words: Arc<Vec<String>>, //~
    language: Arc<String>, //~
    letters: Arc<[char]>,
}

impl Dictionary {
    pub fn new(words: Vec<String>, language: &str) -> Self {
        Self {
            words: Arc::new(words), //?
            language: Arc::new(language.to_owned()), //?
            letters: Arc::from(['a', 'b', 'c']),
        }
    }

    pub fn search(&self, part: &'static str) -> thread::JoinHandle<usize> {
        let words = Arc::clone(&self.words);
        thread::spawn(move || words.iter().filter(|word| word.contains(part)).count())
    }

    pub fn describe(&self) -> String {
        format!("{} with {} letters", self.language, self.letters.len())
    }
}
