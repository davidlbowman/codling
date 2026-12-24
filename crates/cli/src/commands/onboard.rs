use crate::agent::{lint_places, sync};
use crate::output::{places, print, say};
use crate::repo::Repo;
use crate::reports::standards::from_library;
use crate::screen::advise;
use anyhow::{Result, ensure};
use codling_core::{Fit, STANDARDS_DIRECTORY, Standard, Standards, offers, write_standard};

/// Writes down every standard of the library that fits. Whoever commits them
/// agrees to them.
pub(crate) fn run(repo: &Repo, dry_run: bool) -> Result<()> {
    let own = Standards::read(&repo.root)?;
    let mut problem = None;
    let offers = offers(&repo.root, &repo.settings, |standards| {
        let found = lint_places(repo, standards, &repo.root);
        found.map_err(|error| problem = Some(error)).ok()
    })?;
    ensure!(
        !offers.is_empty(),
        "Codling has no standards for these languages yet. `codling skill` helps your agent find some"
    );
    let mut plan = Plan::default();
    for offer in offers {
        let name = offer.name;
        if own.find(name).is_some() {
            plan.kept.push(name);
            continue;
        }
        match offer.fit {
            Fit::Fits { text, left } => {
                let standard = Standard::parse(name, &text)?;
                if !dry_run {
                    write_standard(&repo.root, name, &text, &from_library())?;
                }
                plan.fits.push((standard, left));
            }
            Fit::Scattered { places, files } => plan.scattered.push((name, places, files)),
            Fit::Unused => plan.unused.push(name),
            Fit::Unchecked => plan.unchecked.push(name),
        }
    }
    plan.show(dry_run)?;
    if let Some(problem) = problem {
        say!("{problem}");
    }
    if !dry_run {
        for file in sync(&repo.root, &Standards::read(&repo.root)?)? {
            say!("Updated {file}, so agents know.");
        }
    }
    advise(&plan.advice(dry_run));
    Ok(())
}

#[derive(Default)]
struct Plan {
    /// Each with how many old places there are.
    fits: Vec<(Standard, usize)>,
    /// Each with how many places are in how many files.
    scattered: Vec<(&'static str, usize, usize)>,
    unused: Vec<&'static str>,
    unchecked: Vec<&'static str>,
    /// The codebase already has its own with this name.
    kept: Vec<&'static str>,
}

impl Plan {
    fn show(&self, dry_run: bool) -> Result<()> {
        let (held, ratcheted): (Vec<_>, Vec<_>) =
            self.fits.iter().partition(|(_, left)| *left == 0);
        print(|out| {
            if !held.is_empty() {
                writeln!(out, "Already true here, and held from now on:\n")?;
            }
            for (standard, _) in &held {
                writeln!(out, "  ✓ {}\n    {}", standard.name, standard.intent)?;
            }
            if !ratcheted.is_empty() {
                writeln!(
                    out,
                    "\nNot true yet. What is there can stay, but no more:\n"
                )?;
            }
            for (standard, left) in &ratcheted {
                let left = places(*left);
                writeln!(
                    out,
                    "  ✗ {}  {left}\n    {}",
                    standard.name, standard.intent
                )?;
            }
            if !self.scattered.is_empty() {
                writeln!(
                    out,
                    "\nIn too many files to say where it belongs, so not added:\n"
                )?;
            }
            for (name, count, files) in &self.scattered {
                writeln!(out, "  ? {name}  {} in {files} files", places(*count))?;
            }
            for (label, names) in [
                ("Nothing here does this", &self.unused),
                (
                    "Skipped, because clippy does not work here",
                    &self.unchecked,
                ),
                ("Kept your own", &self.kept),
            ] {
                if !names.is_empty() {
                    writeln!(out, "\n{label}: {}", names.join(", "))?;
                }
            }
            let count = self.fits.len();
            match dry_run {
                true => writeln!(out, "\n{count} would be added. Nothing changed.")?,
                false => writeln!(out, "\nAdded {count} to {STANDARDS_DIRECTORY}/.")?,
            }
            Ok(())
        })
    }

    fn advice(&self, dry_run: bool) -> Vec<(&'static str, String)> {
        if dry_run {
            return vec![("Add them", "codling onboard".into())];
        }
        let mut advice = Vec::new();
        if !self.fits.is_empty() {
            let agree = "commit what you agree with    (you can change any of them)";
            advice.push(("Agree", agree.into()));
            let remove = "codling standard remove NAME";
            advice.push(("Drop the rest", remove.into()));
        }
        if let Some((name, ..)) = self.scattered.first() {
            let step = format!("codling standard add {name} --home PATH");
            advice.push(("Choose a home", step));
        }
        let own = "codling skill    (your agent looks for what only this codebase needs)";
        advice.push(("Find your own", own.into()));
        let check = "codling check --strict    (in CI, or before each commit)";
        advice.push(("Hold the line", check.into()));
        advice
    }
}
