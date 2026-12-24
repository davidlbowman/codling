mod next;

use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use codling_core::{Scan, scan};
use std::io::{BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const EGG: &str = r#"
    .-"-.
   /     \
  |  . .  |   Your egg hasn't hatched yet,
   \     /    but it already knows what to fix first.
    '---'
"#;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Measure every function in a repo
    Scan {
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Print full results as JSON
        #[arg(long)]
        json: bool,
        /// How many of the most complex functions to list
        #[arg(long, default_value_t = 10)]
        top: usize,
    },
    /// Show the most costly debt to fix next, as a work order
    Next {
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Print work orders as JSON, for agents
        #[arg(long)]
        json: bool,
        /// How many work orders to show
        #[arg(long, default_value_t = 1)]
        count: usize,
    },
}

fn main() -> Result<()> {
    let result = match Cli::parse().command {
        None => {
            println!("{EGG}");
            open(Path::new(".")).and_then(|root| next::run(&root, false, 1))
        }
        Some(Command::Scan { path, json, top }) => run_scan(&path, json, top),
        Some(Command::Next { path, json, count }) => next::run(&open(&path)?, json, count),
    };
    // `codling scan | head` closes the pipe early, which is fine.
    match result {
        Err(e)
            if e.downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == ErrorKind::BrokenPipe) =>
        {
            Ok(())
        }
        other => other,
    }
}

fn open(path: &Path) -> Result<PathBuf> {
    let root = path
        .canonicalize()
        .with_context(|| format!("cannot open {}", path.display()))?;
    ensure!(root.is_dir(), "{} is not a directory", path.display());
    Ok(root)
}

fn run_scan(path: &Path, json: bool, top: usize) -> Result<()> {
    let root = open(path)?;

    let started = Instant::now();
    let result = scan(&root);
    let elapsed = started.elapsed();

    let mut out = BufWriter::new(std::io::stdout().lock());
    if json {
        serde_json::to_writer(&mut out, &result).map_err(std::io::Error::from)?;
        writeln!(out)?;
    } else {
        summary(&mut out, &result, elapsed, top)?;
    }
    out.flush()?;
    Ok(())
}

fn summary(out: &mut impl Write, scan: &Scan, elapsed: Duration, top: usize) -> Result<()> {
    writeln!(
        out,
        "Measured {} functions in {} files ({} lines) in {:.2}s",
        scan.totals.functions,
        scan.totals.files,
        scan.totals.lines,
        elapsed.as_secs_f64()
    )?;

    let skipped = &scan.skipped;
    let errors = scan.files.iter().filter(|f| f.syntax_errors).count();
    for (count, what) in [
        (skipped.generated.len(), "generated files skipped"),
        (skipped.too_large.len(), "files over 5 MB skipped"),
        (skipped.unreadable.len(), "paths could not be read"),
        (errors, "files only partly understood"),
    ] {
        if count > 0 {
            writeln!(out, "  {count} {what}")?;
        }
    }

    let mut packages: Vec<_> = scan.packages.iter().collect();
    packages.sort_by_key(|p| std::cmp::Reverse(p.totals.lines));
    if packages.len() > 1 {
        writeln!(out, "\nLargest of {} packages", packages.len())?;
        for p in packages.iter().take(10) {
            writeln!(out, "  {:>9} lines  {}", p.totals.lines, p.path)?;
        }
    }

    let mut functions: Vec<_> = scan
        .files
        .iter()
        .flat_map(|file| file.functions.iter().map(move |f| (file, f)))
        .collect();
    functions.sort_by_key(|(_, f)| std::cmp::Reverse((f.complexity, f.lines)));
    if !functions.is_empty() && top > 0 {
        writeln!(out, "\nMost complex functions")?;
        writeln!(out, "  complexity  lines  nesting")?;
        for (file, f) in functions.iter().take(top) {
            writeln!(
                out,
                "  {:>10}  {:>5}  {:>7}  {}  {}:{}",
                f.complexity, f.lines, f.nesting, f.name, file.path, f.line
            )?;
        }
    }
    Ok(())
}
