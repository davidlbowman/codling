use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub fn plugins(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = fs::read_dir(folder)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<_>>>()?;
    found.sort();
    Ok(found)
}

pub fn load(path: &Path, dry_run: bool) -> io::Result<usize> {
    let code = fs::read(path)?; //~
    if dry_run {
        println!("would load {}", path.display());
        return Ok(0);
    }
    Ok(code.iter().filter(|byte| **byte == b'\n').count())
}

pub fn first_named(paths: &[PathBuf], stem: &str) -> Option<PathBuf> {
    let matching: Vec<PathBuf> = paths //~
        .iter()
        .filter(|path| path.file_stem().is_some_and(|name| name == stem))
        .cloned()
        .collect();
    matching.into_iter().next()
}
