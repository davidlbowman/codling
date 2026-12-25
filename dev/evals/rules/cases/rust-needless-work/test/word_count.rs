pub trait Words {
    fn words(&self) -> Vec<String>;
    fn stream(&self) -> impl Iterator<Item = &str>;
}

impl Words for str {
    fn words(&self) -> Vec<String> {
        self.split_whitespace().map(str::to_lowercase).collect()
    }

    fn stream(&self) -> impl Iterator<Item = &str> {
        self.split_whitespace()
    }
}

pub fn longest(text: &str) -> usize {
    text.words().iter().map(String::len).max().unwrap_or(0) //?
}

pub fn count(text: &str) -> usize {
    Vec::from_iter(text.stream()).len() //~
}

pub fn repeated(text: &str) -> bool {
    let mut words = text.words();
    words.sort_unstable();
    words.windows(2).any(|pair| pair[0] == pair[1])
}

pub fn sentence(text: &str) -> String {
    let pieces: Vec<&str> = text.stream().collect();
    pieces.join(" ")
}
