use crate::commands::next::write_order;
use anyhow::Result;
use codling_core::{Standard, WorkOrder};
use std::fmt::Write;

/// What the agent is asked to do. `start` is the commit it starts from.
pub fn write(
    order: &WorkOrder,
    standard: &Standard,
    test: Option<&str>,
    start: &str,
) -> Result<String> {
    let mut work = Vec::new();
    write_order(&mut work, order)?;
    let mut prompt = format!(
        "Fix one piece of technical debt in this repo. Codling measured it and wrote this work \
         order:\n\n{}\n\
         - Stay within this work order. Add no features and change no behavior.\n\
         - Do not get around the measurement. Leave codling.toml, ignore files and existing tests \
         as they are.\n\
         - Run `codling check --base {start}` when you are done. The target should be better and \
         nothing worse.\n\
         - Do not commit, stash or undo anything. Some uncommitted changes may be from the person you \
         work for.\n\
         - End with at most four short lines for that person: what you changed, how you checked \
         it, and anything they must decide. Codling shows the measurements itself.\n",
        String::from_utf8(work)?
    );
    match test {
        Some(test) => writeln!(prompt, "- Run the tests with `{test}`. They pass now.")?,
        None => writeln!(prompt, "- Say how you checked that behavior is the same.")?,
    }
    if !standard.rules.is_empty() {
        writeln!(prompt, "\nThis codebase has a standard. Follow it:\n")?;
        for rule in &standard.rules {
            writeln!(prompt, "- {}: {}. {}.", rule.id, rule.why, rule.fix)?;
        }
    }
    Ok(prompt)
}
