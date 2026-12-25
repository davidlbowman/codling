use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

pub fn hits_by_path(log: &Path) -> std::io::Result<BTreeMap<String, u64>> {
    let mut hits = BTreeMap::new();
    let reader = BufReader::new(File::open(log)?);
    for line in reader.lines().map_while(Result::ok) { //~
        if let Some(path) = line.split_whitespace().nth(6) {
            *hits.entry(path.to_owned()).or_insert(0) += 1;
        }
    }
    Ok(hits)
}

pub fn rotated_logs(directory: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut found: Vec<PathBuf> = fs::read_dir(directory)?
        .filter_map(|entry| entry.ok()) //~
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "gz"))
        .collect();
    found.sort();
    Ok(found)
}

pub fn all_sizes(paths: &[PathBuf]) -> std::io::Result<Vec<u64>> {
    paths.iter().map(|p| Ok(p.metadata()?.len())).collect()
}
