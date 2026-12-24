//! Goes back in time, ranks the functions with debt, then checks which ranking
//! best predicted the ones that later needed bug fixes.

mod features;
mod judge;
mod rankings;

use anyhow::{Result, ensure};
use clap::Parser;
use codling_core::{
    FileMetrics, FunctionMetrics, History, Limits, Scan, Touch, count_fixes, git, is_test, scan,
};
use codling_telemetry::{Facts, in_span, record};
use judge::judge;
use rankings::rankings;
use std::path::{Path, PathBuf};
use std::time::Instant;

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
    /// Also write what is known about every function to this directory
    #[arg(long)]
    features: Option<PathBuf>,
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

fn main() -> Result<()> {
    let cli = Cli::parse();
    println!("repo\tranking\tskill\tcatch20\thits20");
    record("eval ranking", || {
        for repo in &cli.repos {
            evaluate(repo, &cli)?;
        }
        Ok(())
    })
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
    let result = Hindsight::read(repo, &checkout, &past, cli).and_then(|h| h.report(cli));
    git(repo, &["worktree", "remove", "--force", &checkout_arg])?;
    result
}

/// Records how long it takes, because being fast is a score too.
fn timed_scan(repo: &str, checkout: &Path) -> Scan {
    let started = Instant::now();
    let scan = scan(checkout);
    let mut facts = Facts::new();
    facts.add("codling.repo", repo);
    facts.add("codling.seconds", started.elapsed().as_secs_f64());
    facts.add("codling.lines", scan.totals.lines as f64);
    in_span(&format!("scan {repo}"), || facts.send("codling.eval.speed"));
    scan
}

/// A repo as it was, and what happened to it later.
struct Hindsight {
    name: String,
    checkout: PathBuf,
    scan: Scan,
    limits: Limits,
    history: History,
    later: History,
}

impl Hindsight {
    fn read(repo: &Path, checkout: &Path, past: &str, cli: &Cli) -> Result<Self> {
        let name = repo.file_name().unwrap_or_default().to_string_lossy();
        Ok(Self {
            scan: timed_scan(&name, checkout),
            name: name.into_owned(),
            checkout: checkout.to_path_buf(),
            limits: Limits::default(),
            history: History::read(checkout, "HEAD", cli.window)?,
            later: History::read(repo, &format!("{past}..HEAD"), i32::MAX as usize)?,
        })
    }

    /// Functions outside tests that can be followed through history.
    fn functions(&self) -> impl Iterator<Item = (&FileMetrics, &FunctionMetrics)> {
        let files = self.scan.files.iter().filter(|f| !is_test(&f.path));
        files.flat_map(|file| {
            let functions = file.functions.iter().filter(|f| !f.is_anonymous());
            functions.map(|function| (file.as_ref(), function))
        })
    }

    fn subjects(&self) -> Vec<Subject<'_>> {
        self.functions()
            .map(|(file, function)| Subject {
                path: &file.path,
                function,
                file_lines: file.lines as f64,
                debt: self.limits.tangled_debt(function) as f64 / 1000.0,
                touches: self.history.function(&file.path, &function.name),
                file_touches: self.history.file(&file.path),
                later_fixes: count_fixes(self.later.function(&file.path, &function.name)) as f64,
            })
            .filter(|subject| subject.debt > 0.0)
            .collect()
    }

    fn report(&self, cli: &Cli) -> Result<()> {
        let name = &self.name;
        if let Some(directory) = &cli.features {
            let table = features::table(self)?;
            std::fs::write(directory.join(format!("{name}.tsv")), table)?;
        }
        let subjects = self.subjects();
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
            let mut facts = Facts::new();
            facts.add("codling.repo", name.as_str());
            facts.add("codling.ranking", ranking);
            facts.add("codling.skill", skill);
            facts.add("codling.catch", catch);
            in_span(&format!("judge {name} {ranking}"), || {
                facts.send("codling.eval.ranking");
            });
            println!("{name}\t{ranking}\t{skill:.1}\t{catch:.1}\t{}", result.hits);
        }
        Ok(())
    }
}
