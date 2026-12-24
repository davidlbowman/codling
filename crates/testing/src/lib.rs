//! Throwaway repos for tests.

use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

/// A directory that is deleted when this is dropped.
pub struct TestRepo(TempDir);

impl TestRepo {
    /// Files only, without git.
    pub fn with_files(files: &[(&str, &str)]) -> Self {
        let repo = Self(tempfile::tempdir().unwrap());
        for (path, contents) in files {
            repo.write(path, contents);
        }
        repo
    }

    /// The files are in the first commit, on `main`.
    pub fn with_commit(files: &[(&str, &str)]) -> Self {
        let repo = Self::with_files(files);
        repo.git(&["init", "-q", "-b", "main"]);
        repo.commit("start");
        repo
    }

    pub fn root(&self) -> &Path {
        self.0.path()
    }

    pub fn write(&self, path: &str, contents: &str) {
        let path = self.root().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    pub fn rename(&self, from: &str, to: &str) {
        fs::rename(self.root().join(from), self.root().join(to)).unwrap();
    }

    /// Commits everything, even ignored files.
    pub fn commit(&self, message: &str) {
        self.git(&["add", "-Af"]);
        self.git(&["commit", "-qm", message, "--allow-empty"]);
    }

    pub fn git(&self, args: &[&str]) {
        let output = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(self.root())
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
}

/// Python source of a function with this many branches.
pub fn tangled(name: &str, branches: usize) -> String {
    format!("def {name}(x):\n{}", "    if x: pass\n".repeat(branches))
}
