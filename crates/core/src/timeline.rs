//! How debt changed over time on the tracked branch.

use crate::git::{cache_path, git, read_json_lines, tracked_branch, write_json_lines};
use crate::hash::hash;
use crate::{Assessment, CommitScanner, Health, Settings};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::io;
use std::path::{Path, PathBuf};

/// Goes up whenever the same commit would be judged differently.
const CACHE_VERSION: u32 = 2;

/// The state of the code at one commit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub commit: String,
    #[serde(flatten)]
    pub health: Health,
}

/// Steps on the tracked branch, oldest first, since the commit in the settings.
/// Without one, the last `most`. Each commit is only judged once.
pub fn timeline(root: &Path, settings: &Settings, most: usize) -> io::Result<Vec<Step>> {
    let cache = cache_file(root, settings);
    let mut known: FxHashMap<String, Step> = cache
        .iter()
        .flat_map(|path| read_json_lines(path))
        .map(|step: Step| (step.commit.clone(), step))
        .collect();
    let known_before = known.len();

    let mut scanner = CommitScanner::default();
    let mut steps = Vec::new();
    for commit in commits(root, settings, most)? {
        if !known.contains_key(&commit) {
            let scan = scanner.scan(root, &commit, settings)?;
            let health = Assessment::new(&scan, &settings.limits).health();
            let step = Step {
                commit: commit.clone(),
                health,
            };
            known.insert(commit.clone(), step);
        }
        steps.push(known[&commit].clone());
    }
    if let Some(path) = cache.filter(|_| known.len() > known_before) {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "without a cache it is only slower"
        )]
        let _ = write_json_lines(&path, known.values());
    }
    Ok(steps)
}

/// Oldest first.
fn commits(root: &Path, settings: &Settings, most: usize) -> io::Result<Vec<String>> {
    let branch = tracked_branch(root, settings);
    let list = |args: &[&str]| -> io::Result<Vec<String>> {
        let args = [&["rev-list", "--first-parent", "--reverse"], args, &["--"]].concat();
        Ok(git(root, &args)?.lines().map(str::to_string).collect())
    };
    let Some(since) = &settings.since else {
        return list(&[&format!("--max-count={most}"), &branch]);
    };
    git(root, &["merge-base", "--is-ancestor", since, &branch]).map_err(|_| {
        io::Error::other(format!(
            "{since} in codling.toml is not in the history of {branch}. \
             A shallow clone needs `git fetch --unshallow`"
        ))
    })?;
    let mut commits = vec![git(root, &["rev-parse", "--verify", since])?];
    commits.extend(list(&[&format!("{since}..{branch}")])?);
    Ok(commits)
}

fn cache_file(root: &Path, settings: &Settings) -> Option<PathBuf> {
    // Only what changes the result. A new name should not start over.
    let relevant = Settings {
        ignore: settings.ignore.clone(),
        limits: settings.limits,
        ..Settings::default()
    };
    let key = hash(serde_json::to_string(&relevant).ok()?.as_bytes());
    cache_path(root, &format!("timeline-v{CACHE_VERSION}-{key:016x}"))
}
