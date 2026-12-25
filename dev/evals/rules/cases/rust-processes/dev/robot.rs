use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    name: String,
    steps: u32,
}

impl Command {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_owned(), steps: 1 }
    }

    pub fn arg(mut self, steps: u32) -> Self {
        self.steps = steps;
        self
    }

    pub fn spawn(self, robot: &mut Robot) {
        robot.waiting.push_back(self);
    }
}

#[derive(Default)]
pub struct Robot {
    waiting: VecDeque<Command>,
    pub position: i64,
}

impl Robot {
    pub fn output(&mut self) -> Vec<String> {
        let mut log = Vec::new();
        while let Some(Command { name, steps }) = self.waiting.pop_front() {
            match name.as_str() {
                "forward" => self.position += i64::from(steps),
                "back" => self.position -= i64::from(steps),
                _ => {}
            }
            log.push(format!("{name} {steps}"));
        }
        log
    }
}

pub fn patrol(robot: &mut Robot) -> Vec<String> {
    Command::new("forward").arg(4).spawn(robot);
    Command::new("back").arg(4).spawn(robot);
    robot.output()
}
