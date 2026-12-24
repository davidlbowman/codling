//! Goes back in time, ranks the functions with debt, then checks which ranking
//! best predicted the ones that later needed bug fixes.

use anyhow::{Result, ensure};
use clap::Parser;
use codling_core::{FunctionMetrics, History, Limits, Touch, is_test, scan};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Parser)]
struct Cli {
    /// Repos with full history
    repos: Vec<PathBuf>,
    /// How many commits to go back, and so how many to predict
    #[arg(long, default_value_t = 1500)]
    future: usize,
    /// How many commits of history the rankings may use
    #[arg(long, default_value_t = 2000)]
    window: usize,
}

/// A function as it was at the start, and how often it needed fixing later.
struct Subject<'a> {
    path: &'a str,
    function: &'a FunctionMetrics,
    file_lines: f64,
    /// Limits exceeded, so 1.0 means one limit was doubled.
    debt: f64,
    touches: &'a [Touch],
    file_touches: &'a [Touch],
    later_fixes: f64,
}

type Score = fn(&Subject) -> f64;

fn main() -> Result<()> {
    let cli = Cli::parse();
    println!("repo\tranking\tskill\tcatch20\thits20");
    for repo in &cli.repos {
        evaluate(repo, &cli)?;
    }
    Ok(())
}

fn git(repo: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()?;
    ensure!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}

fn evaluate(repo: &Path, cli: &Cli) -> Result<()> {
    let skip = format!("--skip={}", cli.future);
    let past = git(repo, &["rev-list", "--first-parent", "-n1", &skip, "HEAD"])?;
    ensure!(
        !past.is_empty(),
        "{} has too little history",
        repo.display()
    );

    let temporary = tempfile::tempdir()?;
    let checkout = temporary.path().join("past");
    let checkout_arg = checkout.to_string_lossy().into_owned();
    git(
        repo,
        &["worktree", "add", "-q", "--detach", &checkout_arg, &past],
    )?;
    let result = compare(repo, &checkout, &past, cli);
    git(repo, &["worktree", "remove", "--force", &checkout_arg])?;
    result
}

fn compare(repo: &Path, checkout: &Path, past: &str, cli: &Cli) -> Result<()> {
    let later = History::read(repo, &format!("{past}..HEAD"), i32::MAX as usize)?;
    let history = History::read(checkout, "HEAD", cli.window)?;
    let scan = scan(checkout);
    let limits = Limits::default();
    let mut subjects = Vec::new();
    for file in scan.files.iter().filter(|f| !is_test(&f.path)) {
        for function in &file.functions {
            let debt = limits.debt(function);
            // Nameless functions cannot be followed through history.
            if debt == 0 || function.name.contains("<anonymous>") {
                continue;
            }
            let fixes = later.function(&file.path, &function.name);
            subjects.push(Subject {
                path: &file.path,
                function,
                file_lines: file.lines as f64,
                debt: debt as f64 / 1000.0,
                touches: history.function(&file.path, &function.name),
                file_touches: history.file(&file.path),
                later_fixes: fixes.iter().filter(|t| t.fix).count() as f64,
            });
        }
    }
    let name = repo.file_name().unwrap_or_default().to_string_lossy();
    let fixed = subjects.iter().filter(|s| s.later_fixes > 0.0).count();
    eprintln!(
        "{name}: {} functions with debt, {fixed} later fixed",
        subjects.len()
    );

    let best = judge(&subjects, |s| s.later_fixes);
    for (ranking, score) in rankings() {
        let result = judge(&subjects, score);
        // 0 is as good as random order and 100 is perfect foresight.
        let skill = 100.0 * (result.area - 0.5) / (best.area - 0.5);
        let catch = 100.0 * result.caught / best.caught;
        println!("{name}\t{ranking}\t{skill:.1}\t{catch:.1}\t{}", result.hits);
    }
    Ok(())
}

fn recent(touches: &[Touch], half_life: f64) -> f64 {
    touches
        .iter()
        .map(|t| 0.5f64.powf(t.age as f64 / half_life))
        .sum()
}

fn fixes(touches: &[Touch]) -> f64 {
    touches.iter().filter(|t| t.fix).count() as f64
}

fn rankings() -> Vec<(&'static str, Score)> {
    vec![
        ("longest", |s| s.function.lines as f64),
        ("complexity", |s| s.function.complexity.into()),
        ("debt", |s| s.debt),
        ("file changes", |s| s.file_touches.len() as f64),
        ("shipped before", |s| {
            (1.0 + s.debt) * s.file_touches.len() as f64 / s.file_lines
        }),
        ("changes", |s| s.touches.len() as f64),
        ("changes, then file", |s| {
            s.touches.len() as f64 + 0.1 * s.file_touches.len() as f64
        }),
        ("recent 250", |s| recent(s.touches, 250.0)),
        ("recent 500", |s| recent(s.touches, 500.0)),
        ("recent 1000", |s| recent(s.touches, 1000.0)),
        ("fixes", |s| fixes(s.touches)),
        ("changes+fixes", |s| {
            s.touches.len() as f64 + fixes(s.touches)
        }),
        ("debt*changes", |s| s.debt * (1.0 + s.touches.len() as f64)),
        ("sqrt(debt)*changes", |s| {
            s.debt.sqrt() * (0.5 + s.touches.len() as f64)
        }),
        ("(1+debt)*changes", |s| {
            (1.0 + s.debt) * (0.1 + s.touches.len() as f64)
        }),
        ("ln(debt)*changes", |s| {
            (2.0 + s.debt).ln() * (0.1 + s.touches.len() as f64)
        }),
        ("ln(debt)*recent 500", |s| {
            (2.0 + s.debt).ln() * (0.1 + recent(s.touches, 500.0))
        }),
        ("ln(debt)*recent 1000", |s| {
            (2.0 + s.debt).ln() * (0.1 + recent(s.touches, 1000.0))
        }),
        ("ln(debt)*(changes+file)", |s| {
            (2.0 + s.debt).ln() * (s.touches.len() as f64 + 0.1 * s.file_touches.len() as f64)
        }),
        ("ln(debt)*(recent+file)", |s| {
            (2.0 + s.debt).ln() * (recent(s.touches, 1000.0) + 0.1 * recent(s.file_touches, 1000.0))
        }),
    ]
}

struct Judgement {
    area: f64,
    /// Later fixes in the first 20.
    caught: f64,
    /// How many of the first 20 were fixed at all.
    hits: usize,
}

/// Goes through functions in ranked order. The area is under the line that
/// plots the share of later fixes found against the share of functions seen.
fn judge(subjects: &[Subject], score: Score) -> Judgement {
    let mut order: Vec<&Subject> = subjects.iter().collect();
    order.sort_by(|a, b| {
        score(b)
            .total_cmp(&score(a))
            .then_with(|| (a.path, a.function.line).cmp(&(b.path, b.function.line)))
    });
    let total: f64 = subjects.iter().map(|s| s.later_fixes).sum();
    let (mut found, mut area) = (0.0, 0.0);
    for s in &order {
        let gain = s.later_fixes / total.max(1.0);
        area += (found + gain / 2.0) / order.len() as f64;
        found += gain;
    }
    let first = &order[..order.len().min(20)];
    Judgement {
        area,
        caught: first.iter().map(|s| s.later_fixes).sum(),
        hits: first.iter().filter(|s| s.later_fixes > 0.0).count(),
    }
}
