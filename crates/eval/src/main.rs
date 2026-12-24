//! Goes back in time, ranks a repo's files, then checks which ranking best
//! predicted the files that later needed bug fixes.

use anyhow::{Result, ensure};
use clap::Parser;
use codling_core::{History, Limits, is_test, scan};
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
    #[arg(long, value_delimiter = ',', default_value = "250,500,1000,2000,4000")]
    windows: Vec<usize>,
    /// Share of the code a team could review, in percent
    #[arg(long, default_value_t = 10)]
    budget: usize,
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
    let later = History::read(repo, &format!("{past}..HEAD"), usize::MAX >> 1)?;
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
    println!(
        "  ranking              fixes in {}% of code   top 20 later fixed",
        cli.budget
    );

    let report = |name: &str, score: &dyn Fn(&File) -> u64| {
        let (caught, hits) = judge(&files, score, cli.budget);
        println!("  {name:<20} {caught:>17.1}%   {hits:>12}/20");
    };
    report("largest first", &|f| f.lines);
    report("debt only", &|f| f.debt);
    for window in &cli.windows {
        let history = History::read(checkout, "HEAD", *window)?;
        let changes = history.changes();
        let changes = |f: &File| changes.get(f.path.as_str()).copied().unwrap_or(0);
        report(&format!("changes, {window}"), &|f| changes(f));
        report(&format!("codling, {window}"), &|f| {
            f.debt * (changes(f) + 1)
        });
    }
    report("perfect", &|f| f.fixes * 1_000_000 / f.lines.max(1));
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

/// Reads files in ranked order until the budget runs out. Returns the share of
/// later fixes in those files, and how many of the top 20 were fixed at all.
fn judge(files: &[File], score: &dyn Fn(&File) -> u64, budget: usize) -> (f64, usize) {
    let mut order: Vec<&File> = files.iter().collect();
    order.sort_by(|a, b| score(b).cmp(&score(a)).then_with(|| a.path.cmp(&b.path)));
    let hits = order.iter().take(20).filter(|f| f.fixes > 0).count();

    let limit = files.iter().map(|f| f.lines).sum::<u64>() * budget as u64 / 100;
    let total: u64 = files.iter().map(|f| f.fixes).sum();
    let (mut read, mut caught) = (0, 0);
    for file in order {
        if read + file.lines > limit {
            break;
        }
        read += file.lines;
        caught += file.fixes;
    }
    (100.0 * caught as f64 / total.max(1) as f64, hits)
}
