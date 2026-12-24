//! How debt changed over time on the tracked branch, and between two versions.

use crate::history::git;
use crate::measure::hash;
use crate::{Assessment, Commits, Debts, Key, Kind, Settings, power, total};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Goes up whenever the same commit would be judged differently.
const VERSION: u32 = 1;

/// The state of the code at one commit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub commit: String,
    pub lines: usize,
    pub debt: Debts,
}

impl Step {
    pub fn power(&self) -> u64 {
        power(&self.debt, self.lines)
    }
}

/// The branch the codling lives on, or `HEAD` if there is no such branch.
pub fn tracked_branch(root: &Path, settings: &Settings) -> String {
    let exists = |name: &str| {
        let name = format!("{name}^{{commit}}");
        git(root, &["rev-parse", "--verify", "-q", &name], b"").is_ok()
    };
    if let Some(branch) = &settings.branch {
        // A fresh CI checkout only knows the remote's branches.
        let remote = format!("origin/{branch}");
        return if !exists(branch) && exists(&remote) {
            remote
        } else {
            branch.clone()
        };
    }
    ["main", "master", "origin/main", "origin/master"]
        .iter()
        .find(|b| exists(b))
        .unwrap_or(&"HEAD")
        .to_string()
}

/// Steps on the tracked branch, oldest first, since the commit in the settings.
/// Without one, the last `most`. Each commit is only read once.
pub fn timeline(root: &Path, settings: &Settings, most: usize) -> io::Result<Vec<Step>> {
    let branch = tracked_branch(root, settings);
    let (range, max) = match &settings.since {
        Some(since) => {
            git(root, &["merge-base", "--is-ancestor", since, &branch], b"").map_err(|_| {
                io::Error::other(format!(
                    "{since} in codling.toml is not in the history of {branch}. \
                     A shallow clone needs `git fetch --unshallow`"
                ))
            })?;
            (format!("{since}..{branch}"), usize::MAX >> 33)
        }
        None => (branch.clone(), most),
    };
    let max = format!("--max-count={max}");
    let list = git(
        root,
        &["rev-list", "--first-parent", &max, &range, "--"],
        b"",
    )?;
    let mut list = String::from_utf8_lossy(&list).into_owned();
    if let Some(since) = &settings.since {
        let full = git(root, &["rev-parse", "--verify", since], b"")?;
        list += &String::from_utf8_lossy(&full);
    }
    let mut commits: Vec<&str> = list.lines().collect();
    commits.reverse();

    let path = cache_path(root, settings);
    let mut known: HashMap<String, Step> = HashMap::new();
    if let Some(text) = path.as_ref().and_then(|p| fs::read_to_string(p).ok()) {
        let steps = text.lines().filter_map(|l| serde_json::from_str(l).ok());
        known.extend(steps.map(|s: Step| (s.commit.clone(), s)));
    }
    let mut reader = Commits::default();
    let mut new = Vec::new();
    let mut steps = Vec::new();
    for commit in commits {
        let step = match known.get(commit) {
            Some(step) => step.clone(),
            None => {
                let scan = reader.scan(root, commit, settings)?;
                let found = Assessment::new(&scan, &settings.limits);
                let step = Step {
                    commit: commit.to_string(),
                    lines: found.lines,
                    debt: found.debts(),
                };
                new.push(step.clone());
                step
            }
        };
        steps.push(step);
    }
    if let Some(path) = path
        && !new.is_empty()
    {
        // The cache only saves time, so failing to write it is fine.
        let _ = append(&path, &new);
    }
    Ok(steps)
}

fn cache_path(root: &Path, settings: &Settings) -> Option<PathBuf> {
    // Only what changes the result. A new name should not start over.
    let relevant = Settings {
        ignore: settings.ignore.clone(),
        limits: settings.limits,
        ..Settings::default()
    };
    let key = hash(serde_json::to_string(&relevant).ok()?.as_bytes());
    crate::cache::path(root, &format!("timeline-v{VERSION}-{key:016x}"))
}

fn append(path: &Path, steps: &[Step]) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap_or(path))?;
    let mut text = String::new();
    for step in steps {
        text += &serde_json::to_string(step)?;
        text.push('\n');
    }
    // One write, so two runs at once do not mix their lines.
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    file.write_all(text.as_bytes())
}

/// Where a branch left the tracked branch, which is what it is compared with.
pub fn base(root: &Path, settings: &Settings) -> io::Result<String> {
    let branch = tracked_branch(root, settings);
    let output = git(root, &["merge-base", "HEAD", &branch], b"")?;
    Ok(String::from_utf8_lossy(&output).trim().to_string())
}

/// Debt that is different between two versions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Change {
    pub kind: Kind,
    pub path: String,
    /// Empty for whole files.
    pub name: String,
    pub before: u64,
    pub after: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Comparison {
    pub power_before: u64,
    pub power_after: u64,
    pub debt_before: Debts,
    pub debt_after: Debts,
    /// Largest first.
    pub worse: Vec<Change>,
    pub better: Vec<Change>,
}

pub fn compare(before: &Assessment, after: &Assessment) -> Comparison {
    let (old, new) = (before.items(), after.items());
    let (debt_before, debt_after) = (total(&old), total(&new));
    let mut changes: Vec<Change> = old
        .keys()
        .chain(new.keys().filter(|k| !old.contains_key(*k)))
        .map(|key| Change {
            kind: key.0,
            path: key.1.clone(),
            name: key.2.clone(),
            before: old.get(key).copied().unwrap_or(0),
            after: new.get(key).copied().unwrap_or(0),
        })
        .filter(|c| c.before != c.after)
        .collect();
    forget_moves(&mut changes);
    let by = |is_worse: bool| {
        let mut some: Vec<Change> = changes
            .iter()
            .filter(|c| (c.after > c.before) == is_worse)
            .cloned()
            .collect();
        some.sort_by_key(|c| std::cmp::Reverse(c.before.abs_diff(c.after)));
        some
    };
    Comparison {
        power_before: power(&debt_before, before.lines),
        power_after: power(&debt_after, after.lines),
        debt_before,
        debt_after,
        worse: by(true),
        better: by(false),
    }
}

/// Moving a function to another file is neither better nor worse.
fn forget_moves(changes: &mut Vec<Change>) {
    let mut gone: BTreeMap<Key, Vec<usize>> = BTreeMap::new();
    let key = |c: &Change, debt: u64| (c.kind, c.name.clone(), debt.to_string());
    for (i, c) in changes.iter().enumerate().filter(|(_, c)| c.after == 0) {
        gone.entry(key(c, c.before)).or_default().push(i);
    }
    let mut moved = vec![false; changes.len()];
    for (i, c) in changes.iter().enumerate().filter(|(_, c)| c.before == 0) {
        let from = gone.get_mut(&key(c, c.after)).and_then(Vec::pop);
        if let Some(from) = from {
            moved[i] = true;
            moved[from] = true;
        }
    }
    let mut keep = moved.iter().map(|m| !m);
    changes.retain(|_| keep.next().unwrap_or(true));
}
