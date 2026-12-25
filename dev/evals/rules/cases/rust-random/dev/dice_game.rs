/// The dice come from outside, so a game can be played again.
pub trait Dice {
    fn random(&mut self) -> u8;
}

pub struct Loaded<'a>(pub &'a [u8], pub usize);

impl Dice for Loaded<'_> {
    fn random(&mut self) -> u8 {
        self.1 += 1;
        self.0[(self.1 - 1) % self.0.len()]
    }
}

pub struct Player {
    pub name: String,
    pub points: u32,
}

pub fn round(players: &mut [Player], rng: &mut dyn Dice) {
    for player in players {
        let (first, second) = (rng.random(), rng.random());
        player.points += u32::from(first) + u32::from(second);
        if first == second {
            println!("{} throws a double, thread_rng() would not repeat it", player.name);
        }
    }
}

pub fn leader(players: &[Player]) -> Option<&str> {
    let best = players.iter().map(|player| player.points).max()?;
    players.iter().find(|player| player.points == best).map(|player| player.name.as_str())
}
