//! Tells agents about the standards, in the files they always read.

use anyhow::Result;
use codling_core::{STANDARDS_DIRECTORY, Standard, Standards};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

/// Files that agents always read.
const FILES: [&str; 3] = ["CLAUDE.md", "AGENTS.md", "GEMINI.md"];
const START: &str =
    "<!-- codling:standards. Change codling/ and run `codling standard sync`, not this -->";
const END: &str = "<!-- /codling:standards -->";

/// One line for each standard that holds: what people want, then what Codling
/// enforces. The second part is made from the rule, so it cannot say anything else.
pub(crate) fn describe(standards: &Standards) -> String {
    let decided = standards.all.iter().filter(|s| !s.is_open);
    decided.map(describe_one).collect::<Vec<_>>().join("\n")
}

fn describe_one(standard: &Standard) -> String {
    let list = |names: &[&str], last: &str| {
        let quoted: Vec<String> = names.iter().map(|n| format!("`{n}`")).collect();
        quoted.join(last)
    };
    let paths = |paths: &[String]| {
        let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
        list(&paths, ", ")
    };
    let mut place = match standard.within.as_slice() {
        [] => "Everywhere".to_string(),
        within => format!("In {}", paths(within)),
    };
    if !standard.except.is_empty() {
        write!(place, " except {}", paths(&standard.except)).expect("a string takes any text");
    }
    let old = |is_lint: bool| {
        let old = standard.old_ways().filter(move |w| w.is_lint() == is_lint);
        old.map(|w| w.name.as_str()).collect::<Vec<&str>>()
    };
    let (banned, lints) = (old(false), old(true));
    let mut rules = Vec::new();
    match (&standard.chosen, banned.as_slice()) {
        (Some(chosen), [_, ..]) => {
            rules.push(format!("use `{chosen}`, not {}", list(&banned, " or ")));
        }
        (None, [_, ..]) => rules.push(format!("do not use {}", list(&banned, " or "))),
        (_, []) => {}
    }
    if !lints.is_empty() {
        rules.push(format!("{} finds nothing", list(&lints, " or ")));
    }
    if let Some(check) = &standard.check {
        rules.push(format!("`{check}` has to pass"));
    }
    let file = format!("{STANDARDS_DIRECTORY}/{}.toml", standard.name);
    let intent = standard.intent.trim_end_matches('.');
    format!(
        "- **{intent}.** {place}: {}. (`{file}`)",
        rules.join(", and ")
    )
}

/// Writes the standards into every instruction file, and returns the names of
/// the files that changed.
pub(crate) fn sync(root: &Path, standards: &Standards) -> Result<Vec<String>> {
    let mut changed = Vec::new();
    for path in files(root) {
        let old = fs::read_to_string(&path).unwrap_or_default();
        let new = with_block(&old, &describe(standards));
        if new != old {
            fs::write(&path, new)?;
            let name = path.file_name().unwrap_or_default();
            changed.push(name.to_string_lossy().into_owned());
        }
    }
    Ok(changed)
}

/// Does a file say something else than the standards do now?
pub(crate) fn is_outdated(root: &Path, standards: &Standards) -> bool {
    files(root).iter().any(|path| {
        let text = fs::read_to_string(path).unwrap_or_default();
        with_block(&text, &describe(standards)) != text
    })
}

/// The ones this repo has, or else the first. A file that includes another one,
/// or is a link to it, does not need its own copy.
fn files(root: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let paths = FILES.map(|name| root.join(name));
    let includes_other = |path: &Path| {
        let text = fs::read_to_string(path).unwrap_or_default();
        FILES.iter().any(|name| {
            let is_other = !path.ends_with(name) && root.join(name).exists();
            is_other && text.lines().any(|l| l.trim() == format!("@{name}"))
        })
    };
    for path in paths.iter().filter(|p| p.exists() && !includes_other(p)) {
        let is_same = |other: &PathBuf| other.canonicalize().ok() == path.canonicalize().ok();
        if !found.iter().any(is_same) {
            found.push(path.clone());
        }
    }
    if found.is_empty() {
        found.push(paths[0].clone());
    }
    found
}

/// Puts the lines where they were before, or else at the end. No lines means no
/// block.
fn with_block(text: &str, lines: &str) -> String {
    let block = if lines.is_empty() {
        String::new()
    } else {
        format!(
            "{START}\n## Standards\n\n`codling check` measures these. Follow them even where older code does not.\n\n\
             {lines}\n{END}\n"
        )
    };
    let place = text.find(START).and_then(|start| {
        let end = start + text[start..].find(END)? + END.len();
        Some((start, end))
    });
    match place {
        Some((start, end)) => {
            let after = text[end..].trim_start_matches(['\r', '\n']);
            let gap = if after.is_empty() || block.is_empty() {
                ""
            } else {
                "\n"
            };
            let joined = format!("{}{block}{gap}{after}", &text[..start]);
            if joined.trim().is_empty() {
                String::new()
            } else {
                joined
            }
        }
        None if block.is_empty() => text.to_string(),
        None if text.trim().is_empty() => block,
        None => format!("{}\n\n{block}", text.trim_end()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_its_own_block_changes() {
        let first = with_block("# Ours\n", "- a");
        assert!(first.starts_with("# Ours\n\n<!-- codling:standards"));
        let edited = format!("{first}\nMore of ours.\n");
        let second = with_block(&edited, "- b");
        assert!(second.contains("- b") && !second.contains("- a"));
        assert!(second.ends_with("-->\n\nMore of ours.\n"));
        assert_eq!(with_block(&second, "- b"), second, "twice is the same");
        assert_eq!(with_block(&second, ""), "# Ours\n\nMore of ours.\n");
        assert_eq!(with_block("no end\n", ""), "no end\n");
    }
}
