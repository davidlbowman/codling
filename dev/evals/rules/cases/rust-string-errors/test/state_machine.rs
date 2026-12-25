use std::marker::PhantomData;

pub struct Draft;
pub struct Published;

pub struct Article<State> {
    title: String,
    body: String,
    state: PhantomData<State>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NoTitle,
    TooShort { words: usize },
}

impl Article<Draft> {
    pub fn new(title: String, body: String) -> Self {
        Self { title, body, state: PhantomData }
    }

    pub fn publish(self) -> Result<Article<Published>, (Self, Refusal)> {
        let words = self.body.split_whitespace().count();
        if self.title.is_empty() {
            return Err((self, Refusal::NoTitle));
        }
        if words < 100 {
            return Err((self, Refusal::TooShort { words }));
        }
        Ok(Article { title: self.title, body: self.body, state: PhantomData })
    }
}

impl Article<Published> {
    pub fn page(&self) -> String {
        format!("<h1>{}</h1>\n{}", self.title, self.body)
    }
}

pub fn first_error(refusals: &[Refusal]) -> Option<String> {
    refusals.first().map(|refusal| format!("{refusal:?}"))
}
