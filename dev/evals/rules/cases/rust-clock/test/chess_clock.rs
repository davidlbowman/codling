pub mod timing {
    pub use std::thread::sleep as hold; //?
    pub use std::time::Duration as Span;
    pub use std::time::Instant as Stamp;
}

pub mod game {
    use super::timing::{self, Span, Stamp};

    pub struct Player {
        pub left: Span,
        turn: Option<Stamp>,
    }

    impl Player {
        pub fn new(left: Span) -> Self {
            Self { left, turn: None }
        }

        pub fn start(&mut self) {
            self.turn = Some(<Stamp>::now()); //~
        }

        pub fn stop(&mut self) {
            if let Some(used) = self.turn.take().as_ref().map(Stamp::elapsed) { //~
                self.left = self.left.saturating_sub(used);
            }
        }
    }

    pub fn think(player: &mut Player, moves: u32) {
        player.start();
        (0..moves).for_each(|_| timing::hold(Span::from_millis(10))); //~
        player.stop();
    }
}
