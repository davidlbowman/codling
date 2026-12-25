use std::fmt::Write as _;
use std::fs;
use std::path::Path;

pub struct Entry {
    pub word: String,
    pub pages: Vec<u32>,
}

pub fn render(entries: &[Entry]) -> String {
    let mut out = String::new();
    for entry in entries {
        let _ = write!(out, "{}:", entry.word); //?
        for page in &entry.pages {
            let _ = write!(out, " {page}"); //?
        }
        out.push('\n');
    }
    out
}

pub fn publish(entries: &[Entry], target: &Path) {
    let done = fs::write(target, render(entries)) //~
        .map(|()| entries.len())
        .map_or(0, |count| count);
    println!("indexed {done} words");
}

pub fn swap(new: &Path, live: &Path) -> std::io::Result<()> {
    if live.exists() {
        let _ = fs::remove_file(live.with_extension("old")); //~
        fs::rename(live, live.with_extension("old"))?;
    }
    fs::rename(new, live)
}
