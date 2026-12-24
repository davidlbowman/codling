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
use anyhow::{Context, Result, ensure};
use codling_core::{SETTINGS_FILE, Standard, WorkOrder, git};
use codling_pet::{Feeling, Form, Story, draw_creature};
use std::process::{Command, ExitCode, Stdio};

/// How much of a failed test run to show.
const TEST_LINES_SHOWN: usize = 30;

/// Leaves the changes uncommitted, so a person decides what to keep.
pub fn run(repo: &Repo, args: &FixArgs) -> Result<ExitCode> {
    ensure!(
        args.dry_run || git(&repo.root, &["status", "--porcelain"])?.is_empty(),
        "commit or stash your changes first, so they do not get mixed with the agent's"
    );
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
    let start = git(&repo.root, &["rev-parse", "HEAD"])?;
    let standard = Standard::read(&repo.root, &repo.settings)?;
    let test = repo.settings.test.as_deref();
    let prompt = prompt::write(order, &standard, test, &start)?;
    if args.dry_run {
        print!("{prompt}");
        return Ok(ExitCode::SUCCESS);
    }
    show(&draw_next_foe(order, use_color()))?;
    if let Some(test) = test {
        println!("Running `{test}` first, to be sure it passes today.");
        if let Err(output) = run_tests(repo, test)? {
            println!("{output}\n\nThe tests already fail, so a fix could not be checked.");
            return Ok(ExitCode::FAILURE);
        }
    }

    let agent = Agent::new(args.agent.as_deref(), test)?;
    println!("Sending in {}. It uses your own account.", agent.name());
    let answer = agent.work(&repo.root, &prompt)?;
    println!("{}\n", answer.trim_end());
    judge(repo, order, &start)
}

/// Believes the measurements and the tests, not what the agent says.
fn judge(repo: &Repo, order: &WorkOrder, start: &str) -> Result<ExitCode> {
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
    let dodges = changes_to_ignore_files(repo, start)?;
    if !dodges.is_empty() {
        let reason = format!("It changed what Codling looks at: {}.", dodges.join(", "));
        lose(story.as_ref(), order.debt, &reason)?;
        return Ok(ExitCode::FAILURE);
    }
    let Some(hit) = best_hit(&report.comparison) else {
        lose(story.as_ref(), order.debt, "The debt is still there.")?;
        return Ok(ExitCode::FAILURE);
    };
    if let Some(Err(output)) = &tests {
        println!("{output}");
        lose(story.as_ref(), order.debt, "The tests fail now.")?;
        return Ok(ExitCode::FAILURE);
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
    println!("Nothing is committed. Look at it with `git diff`, and commit it to keep the win.");
    Ok(ExitCode::SUCCESS)
}

/// Hiding a file would look like fixing it.
fn changes_to_ignore_files(repo: &Repo, start: &str) -> Result<Vec<String>> {
    let changed = git(&repo.root, &["diff", "--name-only", start])?;
    let new = git(&repo.root, &["ls-files", "--others", "--exclude-standard"])?;
    let is_ignore_file = |path: &&str| {
        let name = path.rsplit('/').next().unwrap_or(path);
        [".gitignore", ".ignore", SETTINGS_FILE].contains(&name)
    };
    let paths = changed.lines().chain(new.lines());
    Ok(paths.filter(is_ignore_file).map(str::to_string).collect())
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
    println!("{reason} The agent's changes are still in your files, so look at `git diff`.");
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
