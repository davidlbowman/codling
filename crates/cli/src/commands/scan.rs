use crate::output::{Out, print, print_json_line};
use crate::repo::Repo;
use anyhow::Result;
use codling_core::Scan;
use std::cmp::Reverse;
use std::time::{Duration, Instant};

const PACKAGES_SHOWN: usize = 10;

/// Shows what was measured.
pub(crate) fn run(repo: &Repo, json: bool, top: usize) -> Result<()> {
    let started = Instant::now();
    let scan = repo.scan()?;
    let elapsed = started.elapsed();
    if json {
        return print_json_line(&scan);
    }
    print(|out| {
        write_totals(out, &scan, elapsed)?;
        write_packages(out, &scan)?;
        write_functions(out, &scan, top)
    })
}

fn write_totals(out: Out, scan: &Scan, elapsed: Duration) -> Result<()> {
    writeln!(
        out,
        "Measured {} functions in {} files ({} lines) in {:.2}s",
        scan.totals.functions,
        scan.totals.files,
        scan.totals.lines,
        elapsed.as_secs_f64()
    )?;
    let skipped = &scan.skipped;
    let misread = scan.files.iter().filter(|f| f.syntax_errors).count();
    for (count, what) in [
        (skipped.generated.len(), "generated files skipped"),
        (skipped.too_large.len(), "files over 5 MB skipped"),
        (skipped.unreadable.len(), "paths could not be read"),
        (misread, "files only partly understood"),
    ] {
        if count > 0 {
            writeln!(out, "  {count} {what}")?;
        }
    }
    Ok(())
}

fn write_packages(out: Out, scan: &Scan) -> Result<()> {
    let mut packages: Vec<_> = scan.packages.iter().collect();
    if packages.len() < 2 {
        return Ok(());
    }
    packages.sort_by_key(|p| Reverse(p.totals.lines));
    writeln!(out, "\nLargest of {} packages", packages.len())?;
    for package in packages.iter().take(PACKAGES_SHOWN) {
        writeln!(out, "  {:>9} lines  {}", package.totals.lines, package.path)?;
    }
    Ok(())
}

fn write_functions(out: Out, scan: &Scan, top: usize) -> Result<()> {
    let mut functions: Vec<_> = scan
        .files
        .iter()
        .flat_map(|file| file.functions.iter().map(move |f| (file, f)))
        .collect();
    if functions.is_empty() || top == 0 {
        return Ok(());
    }
    functions.sort_by_key(|(_, f)| Reverse((f.complexity, f.lines)));
    writeln!(out, "\nMost complex functions")?;
    writeln!(out, "  complexity  lines  nesting")?;
    for (file, f) in functions.iter().take(top) {
        writeln!(
            out,
            "  {:>10}  {:>5}  {:>7}  {}  {}:{}",
            f.complexity, f.lines, f.nesting, f.name, file.path, f.line
        )?;
    }
    Ok(())
}
