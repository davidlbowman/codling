//! Sends an agent to fix the worst debt, and checks what it did.

mod agent;
mod prompt;

use super::check::{CheckReport, check, write_text};
use super::home::{best_hit, draw_hit, draw_next_foe, progress};
use super::next::find_work;
use crate::args::{FixArgs, NextQuery};
use crate::output::print;
use crate::repo::Repo;
use crate::screen::{beside, use_color, what_now};
use agent::Agent;
use anyhow::{Context, Result};
use codling_core::{DebtKind, SETTINGS_FILE, Standard, WorkOrder, git, snapshot};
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
    let changes = Changes { start, end };
    let outcome = match &answer {
        Ok(answer) => {
            println!("{}\n", answer.trim_end());
            judge(repo, &changes)?
        }
        Err(problem) => {
            println!("{problem:#}\n");
            Outcome::Lost("The agent did not finish.".into())
        }
    };
    show_outcome(repo, order, &outcome)?;
    advise(&advice(repo, order, &changes, &outcome)?);
    Ok(match outcome {
        Outcome::Won(_) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    })
}

/// Snapshots from before and after the agent worked.
struct Changes {
    start: String,
    end: String,
}

impl Changes {
    fn paths(&self, repo: &Repo) -> Result<Vec<String>> {
        let range = ["diff", "--name-only", &self.start, &self.end];
        let paths = git(&repo.root, &range)?;
        Ok(paths.lines().map(str::to_string).collect())
    }
}

enum Outcome {
    Won(CheckReport),
    Unchanged,
    /// With the reason.
    Lost(String),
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
fn judge(repo: &Repo, changes: &Changes) -> Result<Outcome> {
    let paths = changes.paths(repo)?;
    if paths.is_empty() {
        return Ok(Outcome::Unchanged);
    }
    if let Some(path) = paths.iter().find(|p| is_ignore_file(p)) {
        // Hiding a file would look like fixing it.
        let reason = format!("It changed what Codling looks at, in {path}.");
        return Ok(Outcome::Lost(reason));
    }
    let report = check(repo, Some(&changes.start))?;
    print(|out| write_text(out, &report))?;
    if let Some(test) = &repo.settings.test {
        println!("\nRunning `{test}`.");
        if let Err(output) = run_tests(repo, test)? {
            println!("{output}");
            return Ok(Outcome::Lost("The tests fail now.".into()));
        }
    }
    Ok(match best_hit(&report.comparison) {
        Some(_) => Outcome::Won(report),
        None => Outcome::Lost("The debt is still there.".into()),
    })
}

fn is_ignore_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    [".gitignore", ".ignore", SETTINGS_FILE].contains(&name)
}

fn show_outcome(repo: &Repo, order: &WorkOrder, outcome: &Outcome) -> Result<()> {
    let story = repo.story()?;
    match outcome {
        Outcome::Won(report) => {
            if let Some(hit) = best_hit(&report.comparison) {
                show(&draw_hit(hit, use_color()))?;
            }
            match &story {
                Some(story) => celebrate(repo, story, report),
                None => Ok(()),
            }
        }
        Outcome::Unchanged => {
            println!("The agent changed nothing. Its reason is above.");
            Ok(())
        }
        Outcome::Lost(reason) => mourn(story.as_ref(), order, reason),
    }
}

/// What to do now, as a label and what to run or change.
fn advice(
    repo: &Repo,
    order: &WorkOrder,
    changes: &Changes,
    outcome: &Outcome,
) -> Result<Vec<(&'static str, String)>> {
    let mut advice = Vec::new();
    if !changes.paths(repo)?.is_empty() {
        let (start, end) = (&changes.start[..SHORT_HASH], &changes.end[..SHORT_HASH]);
        let look = format!("git diff {start} {end}");
        let undo = format!("git diff --binary {start} {end} | git apply -R");
        advice.push(("Look at the changes", look));
        if matches!(outcome, Outcome::Won(_)) {
            advice.push(("Keep them", "commit them like your own".into()));
        }
        advice.push(("Or undo them", undo));
    }
    match outcome {
        Outcome::Won(_) => {
            if repo.settings.test.is_none() {
                let setting =
                    format!("put test = \"...\" at the top of {SETTINGS_FILE}, no tests ran");
                advice.push(("Be safer next time", setting));
            }
            advice.push(("Fight the next one", "codling fix".into()));
        }
        Outcome::Unchanged | Outcome::Lost(_) => {
            let other = DebtKind::ALL.into_iter().find(|kind| *kind != order.kind);
            if let Some(kind) = other {
                let command = format!("codling fix --kind {}", kind.name());
                advice.push(("Fight something else", command));
            }
            let setting = format!(
                "put ignore = [\"{}\"] at the top of {SETTINGS_FILE}",
                order.path
            );
            advice.push(("Never fix this file", setting));
        }
    }
    Ok(advice)
}

fn celebrate(repo: &Repo, before: &Story, report: &CheckReport) -> Result<()> {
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
    let picture = draw_creature(after, Feeling::Proud, 0);
    show(&beside(&picture, use_color(), &text))
}

fn mourn(story: Option<&Story>, order: &WorkOrder, reason: &str) -> Result<()> {
    if let Some(story) = story {
        let text = [
            story.title(),
            format!("\"{}\"", Feeling::Hurt.say(order.debt as usize)),
        ];
        let picture = draw_creature(story, Feeling::Hurt, 0);
        show(&beside(&picture, use_color(), &text))?;
    }
    println!("{reason}");
    Ok(())
}

fn advise(advice: &[(&str, String)]) {
    println!();
    for line in what_now(advice) {
        println!("{line}");
    }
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
