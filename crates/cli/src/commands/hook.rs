use crate::output::say;
use crate::repo::Repo;
use anyhow::{Context, Result, ensure};
use codling_core::git;
use std::fs;
use std::path::Path;

/// Makes git show the codling after each commit, on this computer only.
pub(crate) fn run(repo: &Repo) -> Result<()> {
    let path = git(
        &repo.root,
        &["rev-parse", "--git-path", "hooks/post-commit"],
    )
    .context("a hook needs a git repo")?;
    let path = repo.root.join(path);
    let program = std::env::current_exe()?;
    let script = script(&program, &repo.root);
    ensure!(
        !path.exists(),
        "you already have a hook in {}. Add this to it yourself:\n\n{script}",
        path.display()
    );
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }
    fs::write(&path, format!("#!/bin/sh\n{script}"))?;
    make_executable(&path)?;
    say!(
        "Your codling now reacts to each commit you make here.\nDelete {} to stop.",
        path.display()
    );
    Ok(())
}

/// Never stops a commit, and stays quiet during a rebase.
fn script(program: &Path, root: &Path) -> String {
    let quote = |path: &Path| {
        let path = path.to_string_lossy().replace('\\', "/");
        format!("'{}'", path.replace('\'', r"'\''"))
    };
    let (program, root) = (quote(program), quote(root));
    format!(
        "# Shows how your codling feels about the commit.\n\
         if [ -x {program} ] && [ ! -d \"$(git rev-parse --git-path rebase-merge)\" ]; then\n  \
         {program} react {root} || true\nfi\n"
    )
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

/// Git for Windows does not need it.
#[cfg(not(unix))]
fn make_executable(_: &Path) -> Result<()> {
    Ok(())
}
