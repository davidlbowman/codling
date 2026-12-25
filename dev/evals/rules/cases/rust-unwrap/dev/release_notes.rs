use std::process::Command;

pub struct Commit {
    pub hash: String,
    pub subject: String,
}

pub fn commits(range: &str) -> Vec<Commit> {
    let output = Command::new("git") //~
        .args(["log", "--format=%h %s", range])
        .output()
        .expect("");
    let text = String::from_utf8(output.stdout).unwrap(); //~
    text.lines()
        .map(|line| {
            let (hash, subject) = line.split_once(' ').expect("the format puts a space there");
            Commit { hash: hash.to_owned(), subject: subject.to_owned() }
        })
        .collect()
}

pub fn notes(commits: &[Commit]) -> String {
    let mut lines: Vec<String> = commits
        .iter()
        .filter(|commit| !commit.subject.starts_with("chore"))
        .map(|commit| format!("- {} ({})", commit.subject, commit.hash))
        .collect();
    lines.sort();
    lines.join("\n")
}
