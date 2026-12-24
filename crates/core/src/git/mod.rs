//! Reads commits by running git.

mod branch;
mod cache;
mod checkout;
mod history;
mod patch;
mod snapshot;

pub use branch::{branch_start, tracked_branch};
pub(crate) use cache::{cache_path, read_json_lines, write_json_lines};
pub use checkout::check_out;
pub use history::{History, Touch, count_fixes, is_fix};
pub use snapshot::snapshot;

use rustc_hash::FxHashMap;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

/// Runs git in `root` and returns what it prints, without surrounding space.
pub fn git(root: &Path, args: &[&str]) -> io::Result<String> {
    let output = git_with_input(root, args, b"", &[0])?;
    Ok(String::from_utf8_lossy(&output).trim().to_string())
}

/// Runs git with `input`, and fails unless its exit code is one of `accepted`.
pub(crate) fn git_with_input(
    root: &Path,
    args: &[&str],
    input: &[u8],
    accepted: &[i32],
) -> io::Result<Vec<u8>> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().expect("stdin is piped");
    // Write from another thread, or both sides can end up waiting forever.
    let output = std::thread::scope(|scope| {
        scope.spawn(move || stdin.write_all(input));
        child.wait_with_output()
    })?;
    if !output.status.code().is_some_and(|c| accepted.contains(&c)) {
        let message = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(format!("git: {}", message.trim())));
    }
    Ok(output.stdout)
}

/// Contents by hash. Hashes that are missing or not files are left out.
pub(crate) fn read_blobs(root: &Path, hashes: &[&str]) -> io::Result<FxHashMap<String, Vec<u8>>> {
    let input = hashes.join("\n");
    let output = git_with_input(root, &["cat-file", "--batch"], input.as_bytes(), &[0])?;
    let mut blobs = FxHashMap::default();
    let mut rest = output.as_slice();
    while let Some(end) = rest.iter().position(|b| *b == b'\n') {
        let header = String::from_utf8_lossy(&rest[..end]).into_owned();
        rest = &rest[end + 1..];
        // `<hash> blob <size>`, or `<hash> missing`
        let mut parts = header.split(' ');
        let (Some(hash), Some("blob"), Some(size)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let size: usize = size.parse().map_err(io::Error::other)?;
        blobs.insert(hash.to_string(), rest[..size].to_vec());
        rest = &rest[size + 1..];
    }
    Ok(blobs)
}
