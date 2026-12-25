#[derive(Debug, Clone)]
pub struct Player {
    pub name: String,
    pub scores: Vec<f64>,
}

impl Player {
    fn best(&self) -> Option<f64> {
        self.scores.iter().copied().max_by(|a, b| a.partial_cmp(b).unwrap()) //~
    }
}

pub fn ranking(players: &[Player]) -> Vec<(&str, f64)> {
    let mut ranking: Vec<(&str, f64)> = players
        .iter()
        .filter(|player| !player.scores.is_empty())
        .map(|player| (player.name.as_str(), player.best().unwrap())) //~
        .collect();
    ranking.sort_by(|a, b| b.1.total_cmp(&a.1));
    ranking
}

pub fn finals(players: &[Player]) -> [String; 2] {
    let names: Vec<String> = ranking(players).iter().take(2).map(|(n, _)| (*n).to_owned()).collect();
    names.try_into().unwrap() //~
}

pub fn parse(row: &str) -> Vec<f64> {
    row.split(';').map(str::parse::<f64>).map(Result::unwrap).collect() //~
}
