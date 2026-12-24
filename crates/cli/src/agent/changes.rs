use crate::repo::Repo;
use anyhow::Result;
use codling_core::git;

const SHORT_HASH: usize = 10;

/// Snapshots from before and after the agent worked.
pub(crate) struct Changes {
    pub start: String,
    pub end: String,
}

impl Changes {
    pub(crate) fn paths(&self, repo: &Repo) -> Result<Vec<String>> {
        let range = ["diff", "--name-only", &self.start, &self.end];
        let paths = git(&repo.root, &range)?;
        Ok(paths.lines().map(str::to_string).collect())
    }

    /// What to do with them, as a label and what to run.
    pub(crate) fn look_and_undo(&self, is_good: bool) -> Vec<(&'static str, String)> {
        let (start, end) = (&self.start[..SHORT_HASH], &self.end[..SHORT_HASH]);
        let look = format!("git diff {start} {end}");
        let undo = format!("git diff --binary {start} {end} | git apply -R");
        let mut advice = vec![("Look at the changes", look)];
        if is_good {
            advice.push(("Keep them", "commit them like your own".into()));
        }
        advice.push(("Or undo them", undo));
        advice
    }
}
