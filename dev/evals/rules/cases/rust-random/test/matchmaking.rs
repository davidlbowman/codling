// needs: fastrand
use fastrand::Rng;

pub struct Lobby {
    waiting: Vec<String>,
    source: Rng,
}

impl Lobby {
    pub fn open() -> Self {
        Self { waiting: Vec::new(), source: Rng::new() } //~
    }

    pub fn join(&mut self, name: &str) {
        self.waiting.push(name.to_owned());
    }

    pub fn pair(&mut self) -> Option<(String, String)> {
        if self.waiting.len() < 2 {
            return None;
        }
        self.source.shuffle(&mut self.waiting); //~
        Some((self.waiting.pop()?, self.waiting.pop()?))
    }

    pub fn starts(&mut self, pair: &(String, String)) -> String {
        if self.source.bool() { pair.0.clone() } else { pair.1.clone() } //~
    }

    pub fn oldest_pair(&mut self) -> Vec<String> {
        let count = self.waiting.len().min(2);
        self.waiting.drain(..count).collect()
    }
}
