use std::collections::BTreeSet;

pub struct Lesson {
    pub title: &'static str,
    pub answer: &'static str,
}

pub const LESSONS: &[Lesson] = &[
    Lesson { title: "Pick columns", answer: "SELECT name FROM planet" },
    Lesson { title: "Add a row", answer: "INSERT INTO planet (name) VALUES ('Mars')" },
    Lesson { title: "Connect", answer: "Connection::open(\"space.db\")" },
];

fn words(sql: &str) -> BTreeSet<String> {
    sql.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_uppercase)
        .collect()
}

pub fn grade(lesson: &Lesson, attempt: &str) -> u8 {
    let expected = words(lesson.answer);
    let given = words(attempt);
    let right = expected.intersection(&given).count();
    (right * 100 / expected.len().max(1)) as u8
}

pub fn next(done: &BTreeSet<&str>) -> Option<&'static Lesson> {
    LESSONS.iter().find(|lesson| !done.contains(lesson.title))
}
