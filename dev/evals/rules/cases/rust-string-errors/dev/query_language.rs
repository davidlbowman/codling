type Parsed<T> = Result<T, String>; //~

#[derive(Debug, Clone, PartialEq)]
pub enum Query {
    Word(String),
    Not(Box<Query>),
    All(Vec<Query>),
}

struct Parser<'a> {
    words: std::iter::Peekable<std::str::SplitWhitespace<'a>>,
}

impl Parser<'_> {
    fn one(&mut self) -> Parsed<Query> { //?
        match self.words.next() {
            Some("not") => Ok(Query::Not(Box::new(self.one()?))),
            Some(word) => Ok(Query::Word(word.to_lowercase())),
            None => Err("the query ends too early".into()), //?
        }
    }

    fn all(&mut self) -> Parsed<Query> { //?
        let mut parts = vec![self.one()?];
        while self.words.peek().is_some() {
            parts.push(self.one()?);
        }
        Ok(if parts.len() == 1 { parts.remove(0) } else { Query::All(parts) })
    }
}

pub fn parse(text: &str) -> Parsed<Query> { //?
    Parser { words: text.split_whitespace().peekable() }.all()
}
