use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub struct Failure {
    pub path: PathBuf,
    pub error: io::Error,
}

pub fn copy_all(files: &[PathBuf], target: &Path) -> Vec<Failure> {
    files
        .iter()
        .filter_map(|path| {
            let name = path.file_name()?;
            let error = fs::copy(path, target.join(name)).err()?;
            Some(Failure { path: path.clone(), error })
        })
        .collect()
}

pub fn modified(path: &Path) -> io::Result<Option<std::time::SystemTime>> {
    match path.metadata() {
        Ok(metadata) => metadata.modified().map(Some),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub fn summary(failures: &[Failure]) -> String {
    let mut lines = Vec::with_capacity(failures.len());
    for Failure { path, error } in failures {
        lines.push(format!("{}: {error}", path.display()));
    }
    lines.join("\n")
}
