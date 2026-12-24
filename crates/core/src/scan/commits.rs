use super::discover::{is_left_out, is_manifest};
use super::{Outcome, Scan, assemble, is_handwritten, measure_bytes};
use crate::git::{git_with_input, read_blobs};
use crate::paths::split;
use crate::{Language, Settings};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use rustc_hash::FxHashSet;
use std::io;
use std::path::Path;

/// How many files each git process reads. Several run side by side.
const FILES_PER_PROCESS: usize = 200;

/// Scans commits without checking them out. Files that did not change between
/// commits are measured once.
#[derive(Default)]
pub struct CommitScanner {
    measured: FxHashMap<CommittedFile, Outcome>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct CommittedFile {
    path: String,
    /// Hash of its contents.
    blob: String,
}

impl CommitScanner {
    pub fn scan(&mut self, root: &Path, commit: &str, settings: &Settings) -> io::Result<Scan> {
        let (files, packages) = list_files(root, commit, settings)?;
        self.measure_new(root, &files)?;
        let outcomes = files.iter().map(|f| self.measured[f].clone()).collect();
        Ok(assemble(outcomes, packages, Vec::new()))
    }

    fn measure_new(&mut self, root: &Path, files: &[CommittedFile]) -> io::Result<()> {
        let new: Vec<&CommittedFile> = files
            .iter()
            .filter(|f| !self.measured.contains_key(f))
            .collect();
        let batches: Vec<Vec<(CommittedFile, Outcome)>> = new
            .par_chunks(FILES_PER_PROCESS)
            .map(|batch| measure_batch(root, batch))
            .collect::<io::Result<_>>()?;
        self.measured.extend(batches.into_iter().flatten());
        Ok(())
    }
}

fn measure_batch(
    root: &Path,
    files: &[&CommittedFile],
) -> io::Result<Vec<(CommittedFile, Outcome)>> {
    let hashes: Vec<&str> = files.iter().map(|f| f.blob.as_str()).collect();
    let blobs = read_blobs(root, &hashes)?;
    let measure = |file: &CommittedFile| match blobs.get(&file.blob) {
        Some(bytes) => measure_bytes(file.path.clone(), bytes),
        None => Outcome::Unreadable(file.path.clone()),
    };
    Ok(files
        .iter()
        .map(|file| ((*file).clone(), measure(file)))
        .collect())
}

/// Calls `read` with the path and contents of every file that people wrote. Also
/// returns the directories of packages.
pub(crate) fn read_commit<T: Send>(
    root: &Path,
    commit: &str,
    settings: &Settings,
    read: impl Fn(&str, &[u8]) -> T + Sync,
) -> io::Result<(Vec<T>, Vec<String>)> {
    let (files, packages) = list_files(root, commit, settings)?;
    let batches: Vec<Vec<T>> = files
        .par_chunks(FILES_PER_PROCESS)
        .map(|batch| {
            let hashes: Vec<&str> = batch.iter().map(|f| f.blob.as_str()).collect();
            let blobs = read_blobs(root, &hashes)?;
            let results = batch.iter().filter_map(|file| {
                let bytes = blobs.get(&file.blob)?;
                is_handwritten(&file.path, bytes).then(|| read(&file.path, bytes))
            });
            Ok(results.collect())
        })
        .collect::<io::Result<_>>()?;
    Ok((batches.into_iter().flatten().collect(), packages))
}

/// Source files in path order, and directories of packages.
fn list_files(
    root: &Path,
    commit: &str,
    settings: &Settings,
) -> io::Result<(Vec<CommittedFile>, Vec<String>)> {
    let ignored = settings.ignored_paths()?;
    let tree = git_with_input(root, &["ls-tree", "-r", "-z", commit, "--"], b"", &[0])?;
    let tree = String::from_utf8_lossy(&tree);
    let mut files = Vec::new();
    let mut packages = Vec::new();
    for file in tree.split('\0').filter_map(parse_entry) {
        let (directory, name) = split(&file.path);
        if is_left_out(&file.path) {
            continue;
        } else if is_manifest(name) {
            packages.push(directory.to_string());
        } else if Language::from_path(&file.path).is_some() && !ignored.matches(&file.path) {
            files.push(file);
        }
    }
    // The walk over the disk skips ignored files even if they are tracked.
    let ignored_by_git = ignored_by_git(root, &files)?;
    files.retain(|f| !ignored_by_git.contains(&f.path));
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok((files, packages))
}

/// `<mode> blob <hash>\t<path>`. Links and submodules are left out.
fn parse_entry(entry: &str) -> Option<CommittedFile> {
    const LINK: &str = "120000";
    let (about, path) = entry.split_once('\t')?;
    let mut about = about.split(' ');
    let (mode, kind, blob) = (about.next()?, about.next()?, about.next()?);
    (mode != LINK && kind == "blob").then(|| CommittedFile {
        path: path.to_string(),
        blob: blob.to_string(),
    })
}

fn ignored_by_git(root: &Path, files: &[CommittedFile]) -> io::Result<FxHashSet<String>> {
    let paths: String = files.iter().flat_map(|f| [f.path.as_str(), "\0"]).collect();
    let args = [
        "-c",
        "core.excludesFile=",
        "check-ignore",
        "--no-index",
        "-z",
        "--stdin",
    ];
    // It exits with 1 when nothing is ignored.
    let output = git_with_input(root, &args, paths.as_bytes(), &[0, 1])?;
    let output = String::from_utf8_lossy(&output);
    Ok(output.split('\0').map(str::to_string).collect())
}
