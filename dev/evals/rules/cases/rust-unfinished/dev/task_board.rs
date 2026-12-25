#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    Todo,
    Doing,
    Done,
}

#[derive(Debug, Clone)]
pub struct Card {
    pub title: String,
    pub column: Column,
}

#[derive(Default)]
pub struct Board {
    cards: Vec<Card>,
}

impl Board {
    pub fn todo(&mut self, title: &str) -> usize {
        self.cards.push(Card { title: title.to_owned(), column: Column::Todo });
        self.cards.len() - 1
    }

    pub fn advance(&mut self, index: usize) -> Option<Column> {
        let card = self.cards.get_mut(index)?;
        card.column = match card.column {
            Column::Todo => Column::Doing,
            Column::Doing | Column::Done => Column::Done,
        };
        Some(card.column)
    }

    pub fn unfinished(&self) -> impl Iterator<Item = &Card> {
        self.cards.iter().filter(|card| card.column != Column::Done)
    }

    pub fn heading(column: Column) -> &'static str {
        match column {
            Column::Todo => "TODO",
            Column::Doing => "In progress",
            Column::Done => "Done",
        }
    }
}
