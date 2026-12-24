use crate::output::say;
use crate::repo::Repo;
use anyhow::{Context, Result, ensure};
use codling_core::{Standard, standard_path};
use serde::Deserialize;
use std::fs;
use std::ops::Range;
use toml::Spanned;

/// The parts of a standard that a choice changes, and where they are.
#[derive(Deserialize)]
struct Choice {
    #[serde(rename = "use")]
    chosen: Option<Spanned<String>>,
    ban: Option<Spanned<Vec<String>>>,
    options: Option<Spanned<Vec<String>>>,
}

/// Chooses a way. Everything else becomes banned. Only those lines change, so
/// comments stay.
pub(super) fn choose(repo: &Repo, name: &str, way: &str) -> Result<()> {
    let path = standard_path(&repo.root, name);
    let text = fs::read_to_string(&path).with_context(|| format!("there is no standard {name}"))?;
    let old = Standard::parse(name, &text)?;
    let ways: Vec<&str> = old.ways.iter().map(|w| w.name.as_str()).collect();
    ensure!(
        ways.contains(&way),
        "{way} is not one of {}",
        ways.join(", ")
    );
    let banned: Vec<&str> = ways.into_iter().filter(|w| *w != way).collect();
    let new = with_choice(&text, way, &banned)?;
    let standard = Standard::parse(name, &new)?;
    ensure!(
        standard.chosen.as_deref() == Some(way) && !standard.is_open,
        "could not change {}",
        path.display()
    );
    fs::write(&path, new)?;
    say!("{name}: {way} from now on, not {}.", banned.join(" or "));
    Ok(())
}

fn with_choice(text: &str, way: &str, banned: &[&str]) -> Result<String> {
    let choice: Choice = toml::from_str(text)?;
    let chosen = format!("use = {way:?}");
    let ban = format!("ban = {banned:?}");
    let mut edits: Vec<(Range<usize>, String)> = Vec::new();
    // From the start of the key to the end of its value.
    let line = |value: Range<usize>| {
        let start = text[..value.start].rfind('\n').map_or(0, |i| i + 1);
        start..value.end
    };
    if let Some(options) = &choice.options {
        edits.push((line(options.span()), format!("{chosen}\n{ban}")));
    } else {
        let both = choice.ban.as_ref().context("nothing is banned yet")?;
        match &choice.chosen {
            Some(old) => {
                edits.push((line(old.span()), chosen));
                edits.push((line(both.span()), ban));
            }
            None => edits.push((line(both.span()), format!("{chosen}\n{ban}"))),
        }
    }
    edits.sort_by_key(|(range, _)| std::cmp::Reverse(range.start));
    let mut new = text.to_string();
    for (range, line) in edits {
        new.replace_range(range, &line);
    }
    Ok(new)
}
