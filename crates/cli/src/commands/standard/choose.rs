use crate::repo::Repo;
use anyhow::{Context, Result, ensure};
use codling_core::{Standard, standard_path};
use std::fs;

/// Chooses a way. Only the `use` line changes, so comments stay.
pub fn choose(repo: &Repo, name: &str, way: &str) -> Result<()> {
    let path = standard_path(&repo.root, name);
    let text = fs::read_to_string(&path).with_context(|| format!("there is no standard {name}"))?;
    let old = Standard::parse(name, &text)?;
    let new = with_choice(&text, way);
    let standard = Standard::parse(name, &new)?;
    ensure!(
        standard.chosen.as_deref() == Some(way),
        "could not change `use` in {}",
        path.display()
    );
    fs::write(&path, new)?;
    match old.chosen {
        Some(old) if old != way => println!("{}: {way} from now on, not {old}.", standard.job),
        _ => println!("{}: {way} from now on.", standard.job),
    }
    Ok(())
}

fn with_choice(text: &str, way: &str) -> String {
    let line = format!("use = {way:?}");
    // Keys after the first table belong to that table.
    let top: Vec<&str> = text.lines().take_while(|l| !l.starts_with('[')).collect();
    let is_use = |l: &&str| l.split('=').next().is_some_and(|key| key.trim() == "use");
    let mut lines: Vec<&str> = text.lines().collect();
    match top.iter().position(is_use) {
        Some(at) => lines[at] = &line,
        None => {
            let is_job = |l: &&str| l.starts_with("job");
            lines.insert(top.iter().position(is_job).map_or(0, |at| at + 1), &line);
        }
    }
    lines.join("\n") + "\n"
}
