#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bracket {
    Team(String),
    Match(Box<Bracket>, Box<Bracket>),
}

pub fn draw(teams: Vec<String>) -> Bracket {
    let mut round: Vec<Bracket> = teams.into_iter().map(Bracket::Team).collect();
    while round.len() > 1 {
        let mut next = Vec::with_capacity(round.len().div_ceil(2));
        let mut left = round.into_iter();
        while let Some(home) = left.next() {
            next.push(match left.next() {
                Some(guest) => Bracket::Match(Box::new(home), Box::new(guest)),
                None => home,
            });
        }
        round = next;
    }
    round //~
        .pop()
        .unwrap()
}

pub fn champion(bracket: &Bracket, wins: &impl Fn(&str, &str) -> bool) -> String {
    match bracket {
        Bracket::Team(name) => name.clone(),
        Bracket::Match(home, guest) => {
            let (home, guest) = (champion(home, wins), champion(guest, wins));
            match (wins(&home, &guest), wins(&guest, &home)) {
                (true, false) => home,
                (false, true) => guest,
                _ => panic!(), //~
            }
        }
    }
}
