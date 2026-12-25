#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
}

#[derive(Debug)]
pub struct Elevator {
    floor: u8,
    top: u8,
    calls: Vec<u8>,
}

impl Elevator {
    pub fn new(top: u8) -> Self {
        assert!(top > 0, "a house with one floor needs no elevator");
        Self { floor: 0, top, calls: Vec::new() }
    }

    pub fn call(&mut self, floor: u8) {
        if floor <= self.top && !self.calls.contains(&floor) {
            self.calls.push(floor);
        }
    }

    pub fn direction(&self) -> Option<Direction> {
        let next = *self.calls.first()?;
        match next.cmp(&self.floor) {
            std::cmp::Ordering::Greater => Some(Direction::Up),
            std::cmp::Ordering::Less => Some(Direction::Down),
            std::cmp::Ordering::Equal => None,
        }
    }

    pub fn step(&mut self) {
        match self.direction() {
            Some(Direction::Up) => self.floor += 1,
            Some(Direction::Down) => self.floor -= 1,
            None if self.calls.is_empty() => {}
            None => match self.calls.remove(0) {
                floor if floor == self.floor => {}
                floor => unreachable!("stopped at {} for a call from {floor}", self.floor),
            },
        }
    }
}
