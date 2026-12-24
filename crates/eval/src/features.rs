//! Everything we could rank by, as a table, so that new rankings can be tried
//! without writing them into Codling first.

use anyhow::Result;
use codling_core::{Copies, History, Limits, Scan, Touch, cost, is_test};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::path::Path;

const COLUMNS: &str = "path\tname\tlines\town_lines\tcomplexity\tcognitive\tnesting\tfile_lines\t\
    file_functions\tdebt\tcost\tchanges\theat\tfixes\tfix_heat\tauthors\ttop_share\tspread\t\
    file_changes\tfile_heat\tfile_fixes\tfile_fix_heat\tfile_authors\tfile_top_share\t\
    file_spread\tused_in\ttested_in\ttodos\tcopies\tlater_changes\tlater_fixes\n";

pub fn table(
    root: &Path,
    scan: &Scan,
    history: &History,
    later: &History,
    limits: &Limits,
) -> Result<String> {
    // Files that mention a name stand in for files that use the function.
    let mut used: HashMap<String, u32> = HashMap::new();
    let mut tested: HashMap<String, u32> = HashMap::new();
    let mut sources = HashMap::new();
    for file in &scan.files {
        let source = String::from_utf8_lossy(&std::fs::read(root.join(&file.path))?).into_owned();
        let words: HashSet<&str> = source
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .collect();
        let counts = if is_test(&file.path) {
            &mut tested
        } else {
            &mut used
        };
        for word in words {
            *counts.entry(word.to_string()).or_default() += 1;
        }
        sources.insert(file.path.as_str(), source);
    }

    let copies = Copies::new(scan);
    let mut out = COLUMNS.to_string();
    for file in scan.files.iter().filter(|f| !is_test(&f.path)) {
        let lines: Vec<&str> = sources[file.path.as_str()].lines().collect();
        let file_touches = history.file(&file.path);
        for f in &file.functions {
            if f.name.contains("<anonymous>") {
                continue;
            }
            let debt = limits.debt(f);
            let touches = history.function(&file.path, &f.name);
            let after = later.function(&file.path, &f.name);
            let short = f.name.rsplit('.').next().unwrap_or(&f.name);
            let end = (f.line - 1 + f.lines).min(lines.len());
            let todos = lines[(f.line - 1).min(end)..end]
                .iter()
                .filter(|l| {
                    ["TODO", "FIXME", "HACK", "XXX"]
                        .iter()
                        .any(|w| l.contains(w))
                })
                .count();
            // Looking for copies is slow and only matters for likely findings.
            let copies = if debt > 0 {
                copies.of(&file.path, f.line).len()
            } else {
                0
            };
            write!(
                out,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{debt}\t{}\t",
                file.path,
                f.name.replace(['\t', '\n'], " "),
                f.lines,
                f.own_lines,
                f.complexity,
                f.cognitive,
                f.nesting,
                file.lines,
                file.functions.len(),
                cost(debt, touches, file_touches),
            )?;
            for touches in [touches, file_touches] {
                let fixes: Vec<Touch> = touches.iter().copied().filter(|t| t.fix).collect();
                let (authors, top_share) = authors(touches);
                write!(
                    out,
                    "{}\t{:.4}\t{}\t{:.4}\t{authors}\t{top_share:.4}\t{:.3}\t",
                    touches.len(),
                    heat(touches),
                    fixes.len(),
                    heat(&fixes),
                    touches.iter().map(|t| t.spread as f64).sum::<f64>()
                        / touches.len().max(1) as f64,
                )?;
            }
            writeln!(
                out,
                "{}\t{}\t{todos}\t{copies}\t{}\t{}",
                used.get(short).unwrap_or(&0),
                tested.get(short).unwrap_or(&0),
                after.len(),
                after.iter().filter(|t| t.fix).count(),
            )?;
        }
    }
    Ok(out)
}

fn heat(touches: &[Touch]) -> f64 {
    touches.iter().map(|t| 250.0 / (250.0 + t.age as f64)).sum()
}

/// How many people changed it, and the share of changes by the busiest one.
fn authors(touches: &[Touch]) -> (usize, f64) {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for touch in touches {
        *counts.entry(touch.author).or_default() += 1;
    }
    let top = counts.values().max().copied().unwrap_or(0);
    (counts.len(), top as f64 / touches.len().max(1) as f64)
}
