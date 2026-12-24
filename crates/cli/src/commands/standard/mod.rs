//! Shows, adds, changes and removes standards. Each is a file, so all of this
//! can be done by hand too.

mod add;
mod choose;

use crate::agent::{is_outdated, sync};
use crate::args::{StandardAction, StandardArgs};
use crate::output::{print, print_json};
use crate::repo::Repo;
use crate::reports::standards::{StandardsReport, measure};
use crate::screen::advise;
use anyhow::{Context, Result};
use codling_core::{LIBRARY, STANDARDS_DIRECTORY, Standards, standard_path};
use std::collections::BTreeSet;
use std::fs;

pub fn run(repo: &Repo, args: &StandardArgs) -> Result<()> {
    match &args.action {
        None => {}
        Some(StandardAction::Add { source }) => add::add(repo, source)?,
        Some(StandardAction::Use { name, way }) => choose::choose(repo, name, way)?,
        Some(StandardAction::Remove { name }) => remove(repo, name)?,
        Some(StandardAction::Sync) => {}
    }
    let standards = Standards::read(&repo.root)?;
    if args.action.is_some() {
        for file in sync(&repo.root, &standards)? {
            println!("Updated {file}, so agents know.");
        }
        println!();
    }
    let report = measure(repo, &standards)?;
    if args.json {
        return print_json(&report);
    }
    if standards.all.is_empty() {
        println!("This codebase has no standards yet. Start with one.");
    }
    print(|out| report.write(out, args.top))?;
    advise(&advice(repo, &standards, &report));
    Ok(())
}

fn remove(repo: &Repo, name: &str) -> Result<()> {
    let standards = Standards::read(&repo.root)?;
    let names: Vec<&str> = standards.all.iter().map(|s| s.name.as_str()).collect();
    standards
        .find(name)
        .with_context(|| format!("there is no standard {name}, only {names:?}"))?;
    fs::remove_file(standard_path(&repo.root, name))?;
    println!("Removed {STANDARDS_DIRECTORY}/{name}.toml.");
    Ok(())
}

fn advice(
    repo: &Repo,
    standards: &Standards,
    report: &StandardsReport,
) -> Vec<(&'static str, String)> {
    let mut advice = Vec::from_iter(report.how_to_decide());
    if is_outdated(&repo.root, standards) {
        advice.push(("Tell your agents", "codling standard sync".into()));
    }
    if report.has_places_left() {
        let steer = "codling steer    (your agent moves old code over)";
        advice.push(("Finish one", steer.into()));
        let check = "codling check --strict    (fails if old code comes back)";
        advice.push(("Hold the line", check.into()));
    }
    let find = "codling skill    (your agent shows what is mixed, and helps you choose)";
    advice.push(("Find one to choose", find.into()));
    let groups: BTreeSet<&str> = LIBRARY
        .iter()
        .filter_map(|(name, _)| Some(name.split_once('-')?.0))
        .collect();
    let groups: Vec<&str> = groups.into_iter().collect();
    let borrow = format!(
        "codling standard add {}, or a file or repo",
        groups.join(" or ")
    );
    advice.push(("Borrow one", borrow));
    advice
}
