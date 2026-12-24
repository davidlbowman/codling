//! Sends an agent to fix the worst debt, and checks what it did.

mod agent;
mod prompt;

use super::check::{CheckReport, check, write_text};
use super::home::{best_hit, draw_hit, draw_next_foe, progress};
use super::next::find_work;
use crate::args::{FixArgs, NextQuery};
use crate::output::print;
use crate::repo::Repo;
use crate::screen::{beside, use_color};
use agent::Agent;
use anyhow::{Context, Result};
use codling_core::{SETTINGS_FILE, Standard, WorkOrder, git, snapshot};
use codling_pet::{Feeling, Form, Story, draw_creature};
use std::process::{Command, ExitCode, Stdio};

/// How much of a failed test run to show.
const TEST_LINES_SHOWN: usize = 30;
const SHORT_HASH: usize = 10;

/// Leaves the changes uncommitted, so a person decides what to keep.
pub fn run(repo: &Repo, args: &FixArgs) -> Result<ExitCode> {
    let query = NextQuery {
        kind: args.kind,
        coverage: None,
        count: 1,
    };
    let work = find_work(repo, &query)?;
    let Some(order) = work.work_orders.first() else {
        println!("Nothing to fix here. Your codling is thriving.");
        return Ok(ExitCode::SUCCESS);
    };
    let test = repo.settings.test.as_deref();
    if !args.dry_run {
        show(&draw_next_foe(order, use_color()))?;
        if !tests_pass_today(repo, test)? {
            return Ok(ExitCode::FAILURE);
        }
    }
    // Uncommitted work, and files the tests made, are not the agent's doing.
    let start = snapshot(&repo.root)?;
    let standard = Standard::read(&repo.root, &repo.settings)?;
    let prompt = prompt::write(order, &standard, test, &start)?;
    if args.dry_run {
        print!("{prompt}");
        return Ok(ExitCode::SUCCESS);
    }

    let agent = Agent::new(args.agent.as_deref(), test)?;
    println!("Sending in {}. It uses your own account.", agent.name());
    let answer = agent.work(&repo.root, &prompt);
    let end = snapshot(&repo.root)?;
    let won = answer.and_then(|answer| {
        println!("{}\n", answer.trim_end());
        is_win(repo, order, &start, &end)
    });
    // Also when something went wrong, because it may have stopped halfway.
    explain_changes(repo, &start, &end)?;
    Ok(if won? {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn tests_pass_today(repo: &Repo, test: Option<&str>) -> Result<bool> {
    let Some(test) = test else {
        return Ok(true);
    };
    println!("Running `{test}` first, to be sure it passes today.");
    let result = run_tests(repo, test)?;
    if let Err(output) = &result {
        println!("{output}\n\nThe tests already fail, so a fix could not be checked.");
    }
    Ok(result.is_ok())
}

/// Believes the measurements and the tests, not what the agent says.
fn is_win(repo: &Repo, order: &WorkOrder, start: &str, end: &str) -> Result<bool> {
    let report = check(repo, Some(start))?;
    print(|out| write_text(out, &report))?;
    let tests = match &repo.settings.test {
        Some(test) => {
            println!("\nRunning `{test}`.");
            Some(run_tests(repo, test)?)
        }
        None => None,
    };
    let story = repo.story()?;
    let dodges = changes_to_ignore_files(repo, start, end)?;
    if !dodges.is_empty() {
        let reason = format!("It changed what Codling looks at: {}.", dodges.join(", "));
        lose(story.as_ref(), order.debt, &reason)?;
        return Ok(false);
    }
    let Some(hit) = best_hit(&report.comparison) else {
        lose(story.as_ref(), order.debt, "The debt is still there.")?;
        return Ok(false);
    };
    if let Some(Err(output)) = &tests {
        println!("{output}");
        lose(story.as_ref(), order.debt, "The tests fail now.")?;
        return Ok(false);
    }
    show(&draw_hit(hit, use_color()))?;
    if let Some(story) = &story {
        win(repo, story, &report)?;
    }
    if tests.is_none() {
        println!(
            "No tests ran. Set `test = \"your test command\"` in {SETTINGS_FILE} to have them \
             checked."
        );
    }
    Ok(true)
}

/// Hiding a file would look like fixing it.
fn changes_to_ignore_files(repo: &Repo, start: &str, end: &str) -> Result<Vec<String>> {
    let changed = git(&repo.root, &["diff", "--name-only", start, end])?;
    let is_ignore_file = |path: &&str| {
        let name = path.rsplit('/').next().unwrap_or(path);
        [".gitignore", ".ignore", SETTINGS_FILE].contains(&name)
    };
    let paths = changed.lines().filter(is_ignore_file);
    Ok(paths.map(str::to_string).collect())
}

/// Shows only the agent's changes, even next to someone's own.
fn explain_changes(repo: &Repo, start: &str, end: &str) -> Result<()> {
    if git(&repo.root, &["diff", "--name-only", start, end])?.is_empty() {
        return Ok(());
    }
    let (start, end) = (&start[..SHORT_HASH], &end[..SHORT_HASH]);
    println!(
        "Nothing is committed.\n  See what the agent did:  git diff {start} {end}\n  \
         Undo only that:          git diff --binary {start} {end} | git apply -R"
    );
    Ok(())
}

fn win(repo: &Repo, before: &Story, report: &CheckReport) -> Result<()> {
    let after = repo.story_if_landed()?;
    let after = after.as_ref().unwrap_or(before);
    let beaten = report.comparison.debt_before.total() - report.comparison.debt_after.total();
    let news = if after.form != before.form && before.form == Form::Sproutling {
        format!("Once this lands, {} evolves!", before.name)
    } else {
        "Once this lands:".into()
    };
    let text = [
        after.title(),
        format!("\"{}\"", Feeling::Proud.say(beaten as usize)),
        String::new(),
        news,
        progress(after),
    ];
    show(&beside(
        &draw_creature(after, Feeling::Proud, 0),
        use_color(),
        &text,
    ))
}

fn lose(story: Option<&Story>, debt: u64, reason: &str) -> Result<()> {
    if let Some(story) = story {
        let text = [
            story.title(),
            format!("\"{}\"", Feeling::Hurt.say(debt as usize)),
        ];
        let picture = draw_creature(story, Feeling::Hurt, 0);
        show(&beside(&picture, use_color(), &text))?;
    }
    println!("{reason}");
    Ok(())
}

fn show(lines: &[String]) -> Result<()> {
    print(|out| {
        writeln!(out)?;
        for line in lines {
            writeln!(out, "{line}")?;
        }
        writeln!(out)?;
        Ok(())
    })
}

/// The end of the output if they fail.
fn run_tests(repo: &Repo, test: &str) -> Result<Result<(), String>> {
    let (shell, flag) = if cfg!(windows) {
        ("cmd", "/C")
    } else {
        ("sh", "-c")
    };
    let output = Command::new(shell)
        .args([flag, test])
        .current_dir(&repo.root)
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("cannot run `{test}`"))?;
    if output.status.success() {
        return Ok(Ok(()));
    }
    let text = [output.stdout, output.stderr].concat();
    let text = String::from_utf8_lossy(&text);
    let lines: Vec<&str> = text.lines().collect();
    let last = &lines[lines.len().saturating_sub(TEST_LINES_SHOWN)..];
    Ok(Err(last.join("\n")))
}
