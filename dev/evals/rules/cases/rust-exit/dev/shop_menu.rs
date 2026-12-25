#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    Start,
    Cart { items: u32 },
    Closed(i32),
}

pub struct Menu {
    screen: Screen,
}

impl Menu {
    pub fn new() -> Self {
        Self { screen: Screen::Start }
    }

    pub fn exit(&mut self, code: i32) {
        self.screen = Screen::Closed(code);
    }

    pub fn abort(&mut self) {
        self.screen = Screen::Start;
    }

    pub fn press(&mut self, key: char) -> &Screen {
        match (&mut self.screen, key) {
            (_, 'q') => self.exit(0),
            (_, 'x') => self.abort(),
            (Screen::Start, '+') => self.screen = Screen::Cart { items: 1 },
            (Screen::Cart { items }, '+') => *items += 1,
            _ => {}
        }
        &self.screen
    }
}

pub fn title(screen: &Screen) -> String {
    match screen {
        Screen::Start => "Welcome".to_owned(),
        Screen::Cart { items } => format!("{items} items, press x to abort"),
        Screen::Closed(code) => format!("exit({code})"),
    }
}
