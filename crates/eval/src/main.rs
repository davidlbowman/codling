//! Goes back in time, ranks a repo's files, then checks which ranking best
//! predicted the files that later needed bug fixes.

use anyhow::{Result, ensure};
use clap::Parser;
use codling_core::{History, Limits, cost, is_test, scan};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Parser)]
struct Cli {
    /// Repos with full history
    repos: Vec<PathBuf>,
    /// How many commits to go back, and so how many to predict
    #[arg(long, default_value_t = 2000)]
    future: usize,
    /// History windows to try, in commits
    #[arg(long, value_delimiter = ',', default_value = "500,1000,2000,4000")]
    windows: Vec<usize>,
}

struct File {
    path: String,
    lines: u64,
    debt: u64,
    fixes: u64,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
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
    let past = git(
        repo,
        &[
            "rev-list",
            "--first-parent",
            "-n1",
            &format!("--skip={}", cli.future),
            "HEAD",
        ],
    )?;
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
    let mut fixes: HashMap<&str, u64> = HashMap::new();
    let mut fix_commits = 0;
    for commit in later.commits.iter().filter(|c| is_fix(&c.subject)) {
        fix_commits += 1;
        for file in &commit.files {
            *fixes.entry(file).or_default() += 1;
        }
    }

    let limits = Limits::default();
    let files: Vec<File> = scan(checkout)
        .files
        .into_iter()
        .filter(|f| !is_test(&f.path) && !f.functions.is_empty())
        .map(|f| File {
            lines: f.lines as u64,
            debt: f.functions.iter().map(|x| limits.debt(x)).sum(),
            fixes: fixes.get(f.path.as_str()).copied().unwrap_or(0),
            path: f.path,
        })
        .collect();
    let fixed = files.iter().filter(|f| f.fixes > 0).count();
    println!(
        "\n{}: {} files, {} later fix commits touching {} of them",
        repo.file_name().unwrap_or_default().to_string_lossy(),
        files.len(),
        fix_commits,
        fixed
    );
    println!("  ranking                  score   top 20 later fixed");

    let best = area(&files, &|f| f.fixes as f64 / f.lines.max(1) as f64);
    let report = |name: &str, score: &dyn Fn(&File) -> f64| {
        // 0 is as good as random order and 100 is perfect foresight.
        let skill = 100.0 * (area(&files, score) - 0.5) / (best - 0.5);
        println!(
            "  {name:<22} {skill:>7.1}   {:>12}/20",
            top_hits(&files, score)
        );
    };
    let per_line = |value: f64, f: &File| value / f.lines.max(1) as f64;
    report("largest first", &|f| f.lines as f64);
    report("smallest first", &|f| -(f.lines as f64));
    report("debt", &|f| f.debt as f64);
    report("debt/line", &|f| per_line(f.debt as f64, f));
    for window in &cli.windows {
        let history = History::read(checkout, "HEAD", *window)?;
        let all = history.changes();
        let mut past_fixes: HashMap<&str, u64> = HashMap::new();
        for file in history
            .commits
            .iter()
            .filter(|c| is_fix(&c.subject))
            .flat_map(|c| &c.files)
        {
            *past_fixes.entry(file).or_default() += 1;
        }
        let get =
            |m: &HashMap<&str, u64>, f: &File| m.get(f.path.as_str()).copied().unwrap_or(0) as f64;
        let changes = |f: &File| get(&all, f);
        let fixes = |f: &File| get(&past_fixes, f);
        let debt = |f: &File| f.debt as f64 / 1000.0;
        println!("  -- last {window} commits");
        report("changes", &changes);
        report("debt*changes", &|f| debt(f) * (changes(f) + 1.0));
        report("changes/line", &|f| per_line(changes(f), f));
        report("fixes/line", &|f| per_line(fixes(f), f));
        report("changes+fixes/line", &|f| {
            per_line(changes(f) + fixes(f), f)
        });
        report("debt*changes/line", &|f| {
            per_line(debt(f) * (changes(f) + 1.0), f)
        });
        // What `codling next` does: files with debt first, in order of cost.
        report("codling", &|f| {
            let cost = cost(f.lines as usize, changes(f) as u64, f.debt) as f64;
            if f.debt > 0 { cost } else { cost - 1e15 }
        });
    }
    Ok(())
}

fn is_fix(subject: &str) -> bool {
    subject
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| {
            matches!(
                w,
                "fix" | "fixes" | "fixed" | "bug" | "bugfix" | "regression"
            )
        })
}

fn ordered<'a>(files: &'a [File], score: &dyn Fn(&File) -> f64) -> Vec<&'a File> {
    let mut order: Vec<&File> = files.iter().collect();
    order.sort_by(|a, b| {
        score(b)
            .total_cmp(&score(a))
            .then_with(|| a.path.cmp(&b.path))
    });
    order
}

fn top_hits(files: &[File], score: &dyn Fn(&File) -> f64) -> usize {
    let order = ordered(files, score);
    order.iter().take(20).filter(|f| f.fixes > 0).count()
}

/// Reads files in ranked order, plotting the share of later fixes found
/// against the share of code read. Returns the area under that line, so
/// finding fixes early and in little code both help.
fn area(files: &[File], score: &dyn Fn(&File) -> f64) -> f64 {
    let lines: u64 = files.iter().map(|f| f.lines).sum();
    let fixes: u64 = files.iter().map(|f| f.fixes).sum();
    let (mut found, mut area) = (0.0, 0.0);
    for file in ordered(files, score) {
        let gain = file.fixes as f64 / fixes.max(1) as f64;
        area += (found + gain / 2.0) * file.lines as f64 / lines.max(1) as f64;
        found += gain;
    }
    area
}
