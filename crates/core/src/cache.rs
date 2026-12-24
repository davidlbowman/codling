use crate::history::{Changes, git};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

/// Goes up whenever the same commit would be read differently.
const VERSION: u32 = 2;

/// Remembers what each commit changed. Commits never change, so entries stay
/// valid until the way we read them does.
///
/// The cache only saves time. If it cannot be read or written, everything is
/// worked out again.
pub(crate) struct Cache {
    pub commits: HashMap<String, Changes>,
    path: Option<PathBuf>,
}

impl Cache {
    pub fn open(root: &Path) -> Self {
        let path = path(root, &format!("history-v{VERSION}"));
        let mut commits = HashMap::new();
        if let Some(file) = path.as_ref().and_then(|p| fs::File::open(p).ok()) {
            // A line cut short by a crash is skipped and read from git again.
            for line in BufReader::new(file).lines().map_while(Result::ok) {
                if let Ok((commit, changes)) = serde_json::from_str(&line) {
                    commits.insert(commit, changes);
                }
            }
        }
        Self { commits, path }
    }

    pub fn add(&mut self, new: Vec<(String, Changes)>) {
        if new.is_empty() {
            return;
        }
        self.commits.extend(new);
        if let Some(path) = &self.path {
            let _ = save(path, &self.commits);
        }
    }
}

/// Inside `.git`, so it is never committed. Results depend on the scanned
/// directory, because paths are relative to it.
pub(crate) fn path(root: &Path, kind: &str) -> Option<PathBuf> {
    let output = git(
        root,
        &["rev-parse", "--git-common-dir", "--show-prefix"],
        b"",
    )
    .ok()?;
    let output = String::from_utf8(output).ok()?;
    let mut lines = output.lines();
    let git_dir = root.join(lines.next()?);
    let prefix = lines.next().unwrap_or("").trim_end_matches('/');
    let name = if prefix.is_empty() {
        "root".to_string()
    } else {
        prefix.replace('%', "%25").replace('/', "%2F")
    };
    Some(git_dir.join("codling").join(format!("{kind}-{name}.jsonl")))
}

/// Writes to a new file and swaps it in, so two runs at once cannot mix.
fn save(path: &Path, commits: &HashMap<String, Changes>) -> std::io::Result<()> {
    let directory = path.parent().expect("the cache lives in a directory");
    fs::create_dir_all(directory)?;
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut out = BufWriter::new(fs::File::create(&temporary)?);
    for entry in commits {
        serde_json::to_writer(&mut out, &entry)?;
        out.write_all(b"\n")?;
    }
    out.flush()?;
    fs::rename(temporary, path)
}
