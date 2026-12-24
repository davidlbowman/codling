mod check;
mod debt;
mod home;
mod mcp;
mod next;
mod watch;

use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use codling_core::{Kind, Scan, Settings, scan_with};
use std::io::{BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Hatch the codling, and write the settings your team shares
    Init {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        name: Option<String>,
        /// How many commits back its story starts
        #[arg(long, default_value_t = 30)]
        back: usize,
    },
    /// Keep your codling on screen while you work
    Watch {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Show how strong each package is
    Team {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value_t = 20)]
        top: usize,
    },
    /// Print a picture of your codling as SVG, for a README
    Badge {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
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
    /// Show all debt, by kind
    Debt {
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Print every finding as JSON
        #[arg(long)]
        json: bool,
        /// How many of each kind to list
        #[arg(long, default_value_t = 5)]
        top: usize,
    },
    /// Show the debt worth fixing next, as a work order
    Next {
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Only this kind of debt
        #[arg(long, value_parser = parse_kind)]
        kind: Option<Kind>,
        /// Test results as LCOV or a Go cover profile
        #[arg(long)]
        coverage: Option<PathBuf>,
        /// Print work orders as JSON, for agents
        #[arg(long)]
        json: bool,
        /// How many work orders to show
        #[arg(long, default_value_t = 1)]
        count: usize,
    },
    /// Show what your changes did to the debt
    Check {
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Commit to compare with [default: where your branch left the main one]
        #[arg(long)]
        base: Option<String>,
        #[arg(long)]
        json: bool,
        /// Print a summary for a pull request
        #[arg(long, conflicts_with = "json")]
        markdown: bool,
        /// Exit with 1 if any debt got worse. Off by default
        #[arg(long)]
        strict: bool,
    },
    /// Let agents ask for work over the Model Context Protocol
    Mcp {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
}

fn parse_kind(name: &str) -> Result<Kind, String> {
    let names: Vec<&str> = Kind::ALL.iter().map(|k| k.name()).collect();
    let found = Kind::ALL.into_iter().find(|k| k.name() == name);
    found.ok_or_else(|| format!("use one of {}", names.join(", ")))
}

fn main() -> Result<()> {
    let result = match Cli::parse().command {
        None => home::run(),
        Some(Command::Init { path, name, back }) => home::init(&path, name, back),
        Some(Command::Watch { path }) => open(&path).and_then(|root| watch::run(&root)),
        Some(Command::Team { path, top }) => home::team(&path, top),
        Some(Command::Badge { path }) => home::badge(&path),
        Some(Command::Scan { path, json, top }) => run_scan(&path, json, top),
        Some(Command::Debt { path, json, top }) => debt::run(&path, json, top),
        Some(Command::Next {
            path,
            kind,
            coverage,
            json,
            count,
        }) => next::find(&path, kind, count, coverage.as_deref()).and_then(|o| next::run(&o, json)),
        Some(Command::Check {
            path,
            base,
            json,
            markdown,
            strict,
        }) => check::find(&path, base.as_deref())
            .and_then(|o| check::run(&o, json, markdown))
            .map(|is_worse| {
                if strict && is_worse {
                    std::process::exit(1);
                }
            }),
        Some(Command::Mcp { path }) => open(&path).and_then(|root| mcp::run(&root)),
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

fn stdout() -> BufWriter<std::io::StdoutLock<'static>> {
    BufWriter::new(std::io::stdout().lock())
}

fn print_json(value: &impl serde::Serialize) -> Result<()> {
    let mut out = stdout();
    serde_json::to_writer_pretty(&mut out, value).map_err(std::io::Error::from)?;
    writeln!(out)?;
    out.flush()?;
    Ok(())
}

/// `725` is `72.5`.
fn tenths(value: u64) -> String {
    format!("{}.{}", value / 10, value % 10)
}

fn run_scan(path: &Path, json: bool, top: usize) -> Result<()> {
    let root = open(path)?;

    let started = Instant::now();
    let result = scan_with(&root, &Settings::read(&root)?)?;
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
