#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Number(f64),
    Plus,
    Times,
}

pub fn tokens(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut rest = text.trim_start();
    while let Some(first) = rest.chars().next() {
        let length = match first {
            '+' | '*' => 1,
            '0'..='9' => rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len()),
            other => panic!("the caller lets only digits, + and * through, not {other:?}"),
        };
        let (token, tail) = rest.split_at(length);
        out.push(match token {
            "+" => Token::Plus,
            "*" => Token::Times,
            number => Token::Number(number.parse().expect("digits are always a number")),
        });
        rest = tail.trim_start();
    }
    out
}

pub fn evaluate(tokens: &[Token]) -> f64 {
    let product = |part: &[Token]| {
        part.iter()
            .filter(|token| **token != Token::Times)
            .map(|token| match token {
                Token::Number(number) => *number,
                _ => unreachable!(), //~
            })
            .product::<f64>()
    };
    tokens.split(|token| *token == Token::Plus).map(product).sum()
}
