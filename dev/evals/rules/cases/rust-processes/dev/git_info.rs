use std::io;
use std::path::Path;
use std::process::Command;

#[derive(Debug)]
pub struct Commit {
    pub hash: String,
    pub author: String,
}

fn parse(line: &str) -> Option<Commit> {
    let (hash, author) = line.split_once(' ')?;
    Some(Commit { hash: hash.to_owned(), author: author.to_owned() })
}

pub fn commits(repository: &Path, count: u32) -> io::Result<Vec<Commit>> {
    let output = Command::new("git") //~
        .arg("-C")
        .arg(repository)
        .args(["log", "--format=%h %an", "-n"])
        .arg(count.to_string())
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr).into_owned()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).lines().filter_map(parse).collect())
}

pub fn is_installed() -> bool {
    Command::new("git").arg("--version").output().is_ok() //~
}
