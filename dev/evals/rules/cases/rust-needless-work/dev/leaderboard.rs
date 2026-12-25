#[derive(Clone, Debug)]
pub struct Score {
    pub player: String,
    pub points: u32,
}

macro_rules! debug_log {
    ($level:expr, $text:expr) => {{
        let text: String = $text;
        if $level > 2 {
            eprintln!("{text}");
        }
    }};
}

pub fn announce(scores: &[Score], level: u8) {
    debug_log!(level, format!("{scores:?}")); //~
    for name in scores.iter().map(|score| score.player.to_uppercase()).collect::<Vec<String>>() { //~
        println!("{name}");
    }
}

pub fn top(scores: &mut Vec<Score>) -> Option<&Score> {
    scores.sort_by_key(|score| std::cmp::Reverse(score.points)); //?
    scores.first()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_best() {
        let one = Score { player: "a".into(), points: 3 };
        let names = [one.clone()].iter().map(|score| score.player.clone()).collect::<Vec<_>>();
        assert_eq!(names.len(), 1);
        assert_eq!(top(&mut vec![one]).map(|score| score.points).unwrap_or("9".len() as u32), 3);
    }
}
