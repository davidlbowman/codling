//! Shows, adds, changes and removes standards. Each is a file, so all of this
//! can be done by hand too.

mod add;
mod choose;

use crate::agent::{Codemod, is_outdated, sync};
use crate::args::{StandardAction, StandardArgs};
use crate::output::{places, print, print_json, say};
use crate::repo::Repo;
use crate::reports::standards::{StandardsReport, measure};
use crate::screen::advise;
use anyhow::{Context, Result, ensure};
use codling_core::{LIBRARY, STANDARDS_DIRECTORY, Standard, Standards, Way, standard_path};
use std::collections::BTreeSet;
use std::fs;

pub(crate) fn run(repo: &Repo, args: &StandardArgs) -> Result<()> {
    match &args.action {
        None => {}
        Some(StandardAction::Add { source, home }) => add::add(repo, source, home)?,
        Some(StandardAction::Use { name, way }) => choose::choose(repo, name, way)?,
        Some(StandardAction::Move { name, dry_run }) => {
            move_code(repo, name, *dry_run)?;
            if *dry_run {
                return Ok(());
            }
        }
        Some(StandardAction::Remove { name }) => remove(repo, name)?,
        Some(StandardAction::Sync) => {}
    }
    let standards = Standards::read(&repo.root)?;
    if args.action.is_some() {
        for file in sync(&repo.root, &standards)? {
            say!("Updated {file}, so agents know.");
        }
        say!();
    }
    let report = measure(repo, &standards)?;
    if args.json {
        return print_json(&report);
    }
    if standards.all.is_empty() {
        say!("This codebase has no standards yet. Start with `codling onboard`.");
    }
    print(|out| report.write(out, args.top))?;
    advise(&advice(repo, &standards, &report));
    Ok(())
}

fn find<'a>(standards: &'a Standards, name: &str) -> Result<&'a Standard> {
    let names: Vec<&str> = standards.all.iter().map(|s| s.name.as_str()).collect();
    standards
        .find(name)
        .with_context(|| format!("there is no standard {name}, only {names:?}"))
}

fn move_code(repo: &Repo, name: &str, dry_run: bool) -> Result<()> {
    let standards = Standards::read(&repo.root)?;
    let standard = find(&standards, name)?;
    ensure!(
        !standard.is_open,
        "choose a way first, with `codling standard use {name} WAY`"
    );
    ensure!(
        standard.old_ways().any(Way::is_movable),
        "{name} does not say what to `swap` or `rewrite`, so an agent has to move it: codling steer"
    );
    let codemod = Codemod::plan(repo, &standards, name)?;
    for (path, moved) in codemod.files() {
        say!("  {moved:>4}  {path}");
    }
    let moved = places(codemod.moved());
    if dry_run {
        say!("{moved} would move. Nothing changed.");
        return Ok(());
    }
    codemod.write(repo)?;
    say!("Moved {moved}. Look at them with git diff, and run your tests.");
    Ok(())
}

fn remove(repo: &Repo, name: &str) -> Result<()> {
    find(&Standards::read(&repo.root)?, name)?;
    fs::remove_file(standard_path(&repo.root, name))?;
    say!("Removed {STANDARDS_DIRECTORY}/{name}.toml.");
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
    if let Some(name) = report.movable() {
        let step = format!("codling standard move {name}    (without an agent)");
        advice.push(("Move old code", step));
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
