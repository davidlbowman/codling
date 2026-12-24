use crate::output::{Out, print, print_json, write_first};
use crate::repo::Repo;
use anyhow::Result;
use codling_core::{Rule, SCHEMA_VERSION, SETTINGS_FILE, Standard, Violation};
use serde::Serialize;

#[derive(Serialize)]
struct StandardReport {
    schema_version: u32,
    /// Ids of the rules that are turned on.
    rules: Vec<String>,
    violations: Vec<Violation>,
}

/// Shows the rules the team chose, and where the code breaks them.
pub fn run(repo: &Repo, json: bool, top: usize) -> Result<()> {
    let standard = Standard::read(&repo.root, &repo.settings)?;
    let violations = standard.check_disk(&repo.root, &repo.settings)?;
    if json {
        return print_json(&StandardReport {
            schema_version: SCHEMA_VERSION,
            rules: standard.rules.into_iter().map(|r| r.id).collect(),
            violations,
        });
    }
    print(|out| {
        if standard.rules.is_empty() {
            return write_introduction(out);
        }
        for rule in &standard.rules {
            write_rule(out, rule, &violations, top)?;
        }
        Ok(())
    })
}

fn write_introduction(out: Out) -> Result<()> {
    let adapters: Vec<&str> = Standard::built_in().collect();
    writeln!(
        out,
        "This codebase has no standard yet. Choose one in {SETTINGS_FILE}:\n\n\
         [standard]\nadapters = {adapters:?}\n\n\
         You can also list a file with your own rules, such as \"standard/team.toml\".\n\
         Or run `codling skill`, and your agent helps you find out what to choose."
    )?;
    Ok(())
}

fn write_rule(out: Out, rule: &Rule, violations: &[Violation], top: usize) -> Result<()> {
    let broken: Vec<&Violation> = violations.iter().filter(|v| v.rule == rule.id).collect();
    if broken.is_empty() {
        writeln!(out, "✓ {}", rule.id)?;
        return Ok(());
    }
    writeln!(out, "\n✗ {}, broken in {}", rule.id, places(broken.len()))?;
    writeln!(out, "  {}\n  Fix: {}", rule.why, rule.fix)?;
    let lines = broken.iter().map(|v| format!("  {}:{}", v.path, v.line));
    write_first(out, top, lines)?;
    writeln!(out)?;
    Ok(())
}

fn places(count: usize) -> String {
    match count {
        1 => "1 place".into(),
        _ => format!("{count} places"),
    }
}
