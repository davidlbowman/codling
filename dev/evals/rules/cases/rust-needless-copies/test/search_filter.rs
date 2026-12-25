#[derive(Clone, Default)]
pub struct Query {
    words: Vec<String>,
    limit: usize,
}

impl Query {
    pub fn word(mut self, word: impl Into<String>) -> Self {
        self.words.push(word.into());
        self.clone() //~
    }

    pub fn limit(self, limit: usize) -> Self {
        Self { limit, ..self }
    }

    pub fn run<'a>(&self, texts: &'a [String]) -> Vec<&'a String> {
        let Query { words, limit } = self.clone(); //~
        texts
            .iter()
            .filter(|text| words.iter().all(|word| text.contains(word.as_str())))
            .take(limit)
            .collect()
    }
}

pub fn best(texts: Vec<String>, query: &Query) -> Option<String> {
    let found = query.run(&texts);
    found.first().map(|text| (*text).clone())
}

pub fn everything(texts: Vec<String>) -> String {
    let mut all = String::new();
    texts.iter().map(ToOwned::to_owned).for_each(|text| all.push_str(&text)); //~
    all
}
