//! Copies standards into this repo, so nobody else can change them later.

use crate::output::say;
use crate::repo::Repo;
use crate::reports::standards::from_library;
use anyhow::{Context, Result, bail, ensure};
use codling_core::{
    Fit, LIBRARY, STANDARDS_DIRECTORY, Standard, git, needs_home, offers, standard_files,
    standard_path, with_homes, write_standard,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// `source` is a name or group from the library, a file, or another repo.
pub(super) fn add(repo: &Repo, source: &str, homes: &[String]) -> Result<()> {
    let (found, from) = find(source)?;
    // All or nothing, so a mistake does not leave half of them behind.
    let mut new = Vec::new();
    for (name, text) in found {
        if standard_path(&repo.root, &name).exists() {
            say!("Kept your own {name}.");
            continue;
        }
        let Some(text) = settle(repo, &name, text, homes)? else {
            say!("Skipped {name}. Say where it belongs: codling standard add {name} --home PATH");
            continue;
        };
        new.push((Standard::parse(&name, &text)?, text));
    }
    for (standard, text) in &new {
        let name = &standard.name;
        write_standard(&repo.root, name, text, &from)?;
        say!("Added {STANDARDS_DIRECTORY}/{name}.toml.");
        if let Some(check) = &standard.check {
            say!("`codling check --strict` will run `{check}` for it. Read that first.");
        }
    }
    Ok(())
}

/// Fills in the home, if a standard asks for one. None if nobody knows it.
fn settle(repo: &Repo, name: &str, text: String, homes: &[String]) -> Result<Option<String>> {
    if !needs_home(&text) {
        return Ok(Some(text));
    }
    if !homes.is_empty() {
        return Ok(Some(with_homes(&text, homes)));
    }
    let mut offers = offers(&repo.root, &repo.settings, |_| None)?.into_iter();
    Ok(match offers.find(|o| o.name == name).map(|o| o.fit) {
        Some(Fit::Fits { text, .. }) => Some(text),
        _ => None,
    })
}

/// Names and contents, and where they are from.
fn find(source: &str) -> Result<(BTreeMap<String, String>, String)> {
    let group = format!("{source}-");
    let in_library = LIBRARY
        .iter()
        .filter(|(name, _)| *name == source || name.starts_with(&group));
    let found: BTreeMap<String, String> = in_library
        .map(|(name, text)| (name.to_string(), text.to_string()))
        .collect();
    if !found.is_empty() {
        return Ok((found, from_library()));
    }
    let path = Path::new(source);
    if path.is_dir() {
        let inside = path.join(STANDARDS_DIRECTORY);
        let directory = if inside.is_dir() { &inside } else { path };
        let found = standard_files(directory)?;
        ensure!(!found.is_empty(), "{source} has no standards");
        return Ok((found, origin(path)));
    }
    if !path.is_file() {
        let names = LIBRARY.map(|(name, _)| name).join("\n  ");
        bail!("{source} is not a file, a directory or one of\n  {names}");
    }
    let name = path.file_stem().context("a standard needs a name")?;
    let text = fs::read_to_string(path)?;
    let directory = path.canonicalize()?;
    let from = origin(directory.parent().unwrap_or(path));
    Ok((
        BTreeMap::from([(name.to_string_lossy().into(), text)]),
        from,
    ))
}

/// The repo and commit of a directory. Not its address or full path, which can
/// be private.
fn origin(directory: &Path) -> String {
    let top = git(directory, &["rev-parse", "--show-toplevel"]);
    let root = match &top {
        Ok(top) => Path::new(top).to_path_buf(),
        Err(_) => directory.canonicalize().unwrap_or_default(),
    };
    let name = root.file_name().unwrap_or_default().to_string_lossy();
    match git(directory, &["rev-parse", "--short", "HEAD"]) {
        Ok(commit) => format!("{name}@{commit}"),
        Err(_) => name.into_owned(),
    }
}
