use super::git;
use crate::Settings;
use std::io;
use std::path::Path;

/// The branch the codling lives on, or `HEAD` if there is no such branch.
pub fn tracked_branch(root: &Path, settings: &Settings) -> String {
    let exists = |name: &str| {
        let commit = format!("{name}^{{commit}}");
        git(root, &["rev-parse", "--verify", "-q", &commit]).is_ok()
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
        .into_iter()
        .find(|b| exists(b))
        .unwrap_or("HEAD")
        .to_string()
}

/// Where the current branch left the tracked branch.
pub fn branch_start(root: &Path, settings: &Settings) -> io::Result<String> {
    let branch = tracked_branch(root, settings);
    git(root, &["merge-base", "HEAD", &branch])
}
