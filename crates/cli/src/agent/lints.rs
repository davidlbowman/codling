//! Lets clippy find and fix what a standard bans by the name of a lint.

use crate::repo::Repo;
use crate::trace::in_span;
use anyhow::{Context, Result, bail};
use codling_core::{LintFinding, Place, Rewritten, Standards, check_out, snapshot};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, Stdio};

/// Unless the repo has its own.
const CLIPPY: &str = "cargo clippy --workspace";

/// Everything else is off, so that nothing else gets fixed.
const OFF: [&str; 5] = [
    "clippy::all",
    "clippy::pedantic",
    "clippy::nursery",
    "clippy::restriction",
    "clippy::cargo",
];

/// Every place that a standard knows, in the files on disk.
pub(crate) fn places(repo: &Repo, standards: &Standards) -> Result<Vec<Place>> {
    let mut places = standards.places(&repo.root, &repo.settings)?;
    places.extend(lint_places(repo, standards, &repo.root)?);
    places.sort();
    Ok(places)
}

/// The same for a commit. Lints that find nothing now are skipped, because there
/// cannot be more than before.
pub(crate) fn places_in_commit(
    repo: &Repo,
    standards: &Standards,
    commit: &str,
    now: &[Place],
) -> Result<Vec<Place>> {
    let mut places = standards.places_in_commit(&repo.root, commit, &repo.settings)?;
    if now.iter().any(|place| standards.is_lint(place)) {
        let files = check_out(&repo.root, commit)?;
        // It may be from before there was any Rust.
        if files.join("Cargo.toml").exists() {
            places.extend(lint_places(repo, standards, &files)?);
            places.sort();
        }
    }
    Ok(places)
}

/// Only the places that lints find. `files` can be another version of the repo.
pub(crate) fn lint_places(repo: &Repo, standards: &Standards, files: &Path) -> Result<Vec<Place>> {
    let mut places = Vec::new();
    for with_tests in [false, true] {
        let lints = standards.lints(with_tests);
        if !lints.is_empty() {
            let found = clippy(repo, files, &lints, with_tests, false)?;
            places.extend(standards.places_of_lints(&found, with_tests));
        }
    }
    Ok(places)
}

/// Files that clippy can fix by itself, fixed. Nothing is written to the repo.
pub(super) fn fix_lints(repo: &Repo, name: &str) -> Result<Vec<Rewritten>> {
    let mut standards = Standards::read(&repo.root)?;
    standards.all.retain(|s| s.name == name);
    let has_lints = |with_tests| !standards.lints(with_tests).is_empty();
    let with_tests = has_lints(true);
    if !with_tests && !has_lints(false) {
        return Ok(Vec::new());
    }
    let files = check_out(&repo.root, &snapshot(&repo.root)?)?;
    let count = |places: Vec<Place>| {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for place in places {
            *counts.entry(place.path).or_default() += 1;
        }
        counts
    };
    let before = count(lint_places(repo, &standards, &files)?);
    clippy(repo, &files, &standards.lints(with_tests), with_tests, true)?;
    let after = count(lint_places(repo, &standards, &files)?);
    let mut fixed = Vec::new();
    for (path, count) in before {
        let moved = count.saturating_sub(after.get(&path).copied().unwrap_or(0));
        if moved > 0 {
            let old = std::fs::read_to_string(repo.root.join(&path))?;
            let text = std::fs::read_to_string(files.join(&path))?;
            let text = with_line_ends_of(&old, &text);
            fixed.push(Rewritten { path, text, moved });
        }
    }
    Ok(fixed)
}

/// Git can change how lines end when it checks out a file.
fn with_line_ends_of(old: &str, text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    match old.contains("\r\n") {
        true => text.replace('\n', "\r\n"),
        false => text,
    }
}

/// Runs in the repo itself, so that both versions get the same compiler.
fn clippy(
    repo: &Repo,
    files: &Path,
    lints: &BTreeSet<&str>,
    with_tests: bool,
    fix: bool,
) -> Result<Vec<LintFinding>> {
    // Cargo cannot tell two versions of a package apart, so with one directory it
    // would answer for the wrong one.
    let version = if files == repo.root { "now" } else { "other" };
    let own = repo.settings.clippy.as_deref().unwrap_or(CLIPPY);
    let mut words = own.split_whitespace();
    let mut command = Command::new(words.next().context("`clippy` in codling.toml is empty")?);
    command
        .args(words)
        .args(["--message-format=json", "--quiet"])
        .arg("--manifest-path")
        .arg(files.join("Cargo.toml"))
        .env(
            "CARGO_TARGET_DIR",
            repo.root.join("target/codling").join(version),
        )
        .env("CLIPPY_CONF_DIR", &repo.root)
        .current_dir(&repo.root)
        .stdin(Stdio::null());
    if with_tests {
        command.arg("--all-targets");
    }
    if fix {
        command.args(["--fix", "--allow-dirty", "--allow-staged"]);
    }
    command.args(["--", "--cap-lints=warn"]);
    command.args(OFF.iter().flat_map(|lint| ["-A", lint]));
    command.args(
        lints
            .iter()
            .flat_map(|l| ["-W", l.trim_start_matches("rust::")]),
    );
    let output =
        in_span("clippy", || command.output()).with_context(|| format!("cannot run `{own}`"))?;
    let messages = messages(&String::from_utf8_lossy(&output.stdout));
    if output.status.success() {
        ensure_known(&messages)?;
        let found: BTreeSet<LintFinding> = messages.iter().flat_map(findings).collect();
        return Ok(found.into_iter().collect());
    }
    let error = messages.iter().find(|m| m["level"] == "error").map(text);
    let error = error.unwrap_or_else(|| first_error(&String::from_utf8_lossy(&output.stderr)));
    let advice = match repo.settings.clippy {
        None => "\nIf this code needs another command, set `clippy` in codling.toml to it.",
        Some(_) => "",
    };
    bail!("`{own}` failed: {error}{advice}")
}

/// Everything the compiler has to say. Each line is about one thing.
fn messages(output: &str) -> Vec<Value> {
    let lines = output.lines();
    let lines = lines.filter_map(|line| serde_json::from_str::<Value>(line).ok());
    lines
        .filter_map(|line| line.get("message").cloned())
        .collect()
}

fn text(message: &Value) -> String {
    message["message"].as_str().unwrap_or_default().to_string()
}

fn ensure_known(messages: &[Value]) -> Result<()> {
    let unknown = messages.iter().map(text);
    match unknown.into_iter().find(|t| t.starts_with("unknown lint")) {
        Some(unknown) => bail!("clippy does not know that: {unknown}"),
        None => Ok(()),
    }
}

/// What went wrong, without the whole log of a build.
fn first_error(log: &str) -> String {
    let mut lines = log.lines().map(str::trim);
    let error = lines.find_map(|line| line.strip_prefix("error: "));
    error.unwrap_or_else(|| log.trim()).to_string()
}

fn findings(message: &Value) -> Vec<LintFinding> {
    let Some(code) = message["code"]["code"].as_str() else {
        return Vec::new();
    };
    let lint = match code.contains("::") {
        true => code.to_string(),
        false => format!("rust::{code}"),
    };
    let spans = message["spans"].as_array().into_iter().flatten();
    let spans = spans.filter(|span| span["is_primary"] == true);
    let find = |span: &Value| {
        let path = span["file_name"].as_str()?.replace('\\', "/");
        let number = |name: &str| span[name].as_u64().and_then(|n| usize::try_from(n).ok());
        // Code from other packages is not ours to change.
        let is_ours = !Path::new(&path).is_absolute();
        is_ours.then_some(LintFinding {
            lint: lint.clone(),
            path,
            line: number("line_start")?,
            column: number("column_start")?,
        })
    };
    spans.filter_map(find).collect()
}
