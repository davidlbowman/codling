use std::collections::{HashMap, HashSet};

pub struct Answer<'a> {
    pub person: &'a str,
    pub choice: &'a str,
}

fn tally<'a>(answers: &[Answer<'a>]) -> impl Iterator<Item = (&'a str, usize)> + use<'a> {
    let mut counts: HashMap<&'a str, usize> = HashMap::new();
    for answer in answers {
        *counts.entry(answer.choice).or_default() += 1;
    }
    counts.into_iter() //?
}

pub fn first_three(answers: &[Answer<'_>]) -> Vec<String> {
    tally(answers).take(3).map(|(choice, count)| format!("{choice}: {count}")).collect() //~
}

pub fn most(answers: &[Answer<'_>]) -> usize {
    tally(answers).map(|(_, count)| count).max().unwrap_or(0)
}

pub fn people(answers: &[Answer<'_>]) -> usize {
    answers.iter().map(|answer| answer.person).collect::<HashSet<_>>().len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let answers = [Answer { person: "a", choice: "tea" }];
        let names: Vec<_> = HashSet::from(["x", "y"]).into_iter().collect();
        assert_eq!(names.len(), 2);
        assert_eq!(first_three(&answers), ["tea: 1"]);
    }
}
