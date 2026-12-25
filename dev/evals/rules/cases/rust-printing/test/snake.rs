// needs: crossterm
use crossterm::cursor::MoveTo;
use crossterm::style::Print;
use crossterm::{execute, queue};
use std::collections::VecDeque;
use std::io::{self, Write, stdout};

pub struct Snake {
    body: VecDeque<(u16, u16)>,
}

impl Snake {
    pub fn new(head: (u16, u16)) -> Self {
        Self { body: VecDeque::from([head]) }
    }

    pub fn crawl(&mut self, (dx, dy): (i16, i16), grows: bool) {
        if let Some((x, y)) = self.body.front().copied() {
            self.body.push_front((x.saturating_add_signed(dx), y.saturating_add_signed(dy)));
        }
        if !grows {
            self.body.pop_back();
        }
    }

    pub fn draw(&self, out: &mut impl Write) -> io::Result<()> {
        for (x, y) in &self.body {
            queue!(out, MoveTo(*x, *y), Print('o'))?;
        }
        out.flush()
    }
}

pub fn game_over(score: usize) -> io::Result<()> {
    execute!(stdout(), MoveTo(0, 0), Print(format!("Game over: {score}"))) //~
}
