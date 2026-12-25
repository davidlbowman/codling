#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gift {
    Book(String),
    Wrapped(Box<Gift>),
}

impl Gift {
    pub fn wrap(self) -> Self {
        Self::Wrapped(Box::new(self))
    }

    /// Takes one layer of paper off. A gift without paper stays as it is.
    pub fn unwrap(self) -> Self {
        match self {
            Self::Wrapped(inner) => *inner,
            bare => bare,
        }
    }

    pub fn layers(&self) -> usize {
        match self {
            Self::Wrapped(inner) => 1 + inner.layers(),
            Self::Book(_) => 0,
        }
    }
}

pub fn open(mut gift: Gift) -> Gift {
    while gift.layers() > 0 {
        gift = gift.unwrap();
    }
    gift
}

pub fn title(gift: Option<Gift>) -> String {
    match gift.map(open).unwrap_or(Gift::Book(String::new())) {
        Gift::Book(title) => title,
        wrapped => format!("call .unwrap() on {wrapped:?} first"),
    }
}
