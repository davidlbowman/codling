//! Everything we could rank by, as a table, so that new rankings can be tried
//! without writing them into Codling first.

use crate::Hindsight;
use anyhow::Result;
use codling_core::{
    CopyIndex, FileMetrics, FunctionMetrics, Touch, cost, count_fixes, heat, is_test,
};
use std::collections::{BTreeSet, HashMap};
use std::fs;

const TODO_MARKERS: [&str; 4] = ["TODO", "FIXME", "HACK", "XXX"];

/// A name and a value for each column.
type Row = Vec<(String, String)>;

pub(crate) fn table(hindsight: &Hindsight) -> Result<String> {
    let sources = Sources::read(hindsight)?;
    let copies = CopyIndex::new(&hindsight.scan);
    let mut table = String::new();
    for (file, function) in hindsight.functions() {
        let row = row(hindsight, &sources, &copies, file, function);
        let (names, values): (Vec<String>, Vec<String>) = row.into_iter().unzip();
        if table.is_empty() {
            table += &(names.join("\t") + "\n");
        }
        table += &(values.join("\t") + "\n");
    }
    Ok(table)
}

fn row(
    hindsight: &Hindsight,
    sources: &Sources,
    copies: &CopyIndex,
    file: &FileMetrics,
    f: &FunctionMetrics,
) -> Row {
    let debt = hindsight.limits.tangled_debt(f);
    let touches = hindsight.history.function(&file.path, &f.name);
    let file_touches = hindsight.history.file(&file.path);
    let later = hindsight.later.function(&file.path, &f.name);
    // Looking for copies is slow and only matters for likely findings.
    let copies = if debt > 0 {
        copies.copies_of(&file.path, f.line).len()
    } else {
        0
    };
    let mut row = vec![
        ("path".into(), file.path.clone()),
        ("name".into(), f.name.replace(['\t', '\n'], " ")),
        ("lines".into(), f.lines.to_string()),
        ("own_lines".into(), f.own_lines.to_string()),
        ("complexity".into(), f.complexity.to_string()),
        ("cognitive".into(), f.cognitive.to_string()),
        ("nesting".into(), f.nesting.to_string()),
        ("file_lines".into(), file.lines.to_string()),
        ("file_functions".into(), file.functions.len().to_string()),
        ("debt".into(), debt.to_string()),
        ("cost".into(), cost(debt, touches, file_touches).to_string()),
    ];
    row.extend(history_columns("", touches));
    row.extend(history_columns("file_", file_touches));
    row.extend([
        ("used_in".into(), sources.used_in(f).to_string()),
        ("tested_in".into(), sources.tested_in(f).to_string()),
        ("todos".into(), sources.todos(file, f).to_string()),
        ("copies".into(), copies.to_string()),
        ("later_changes".into(), later.len().to_string()),
        ("later_fixes".into(), count_fixes(later).to_string()),
    ]);
    row
}

fn history_columns(prefix: &str, touches: &[Touch]) -> Row {
    let fixes: Vec<Touch> = touches.iter().copied().filter(|t| t.is_fix).collect();
    let mut by_author: HashMap<u64, usize> = HashMap::new();
    for touch in touches {
        *by_author.entry(touch.author).or_default() += 1;
    }
    let busiest = by_author.values().max().copied().unwrap_or(0);
    let spread: usize = touches.iter().map(|t| t.spread).sum();
    let average = |sum: usize| sum as f64 / touches.len().max(1) as f64;
    let heat = |touches: &[Touch]| format!("{:.3}", heat(touches) as f64 / 1000.0);
    [
        ("changes", touches.len().to_string()),
        ("heat", heat(touches)),
        ("fixes", fixes.len().to_string()),
        ("fix_heat", heat(&fixes)),
        ("authors", by_author.len().to_string()),
        ("top_share", format!("{:.4}", average(busiest))),
        ("spread", format!("{:.3}", average(spread))),
    ]
    .map(|(name, value)| (format!("{prefix}{name}"), value))
    .into()
}

/// The text of every file. Files that mention a name stand in for files that
/// use the function.
struct Sources<'a> {
    by_path: HashMap<&'a str, String>,
    /// How many files mention each word.
    used: HashMap<String, u32>,
    tested: HashMap<String, u32>,
}

impl<'a> Sources<'a> {
    fn read(hindsight: &'a Hindsight) -> Result<Self> {
        let mut sources = Self {
            by_path: HashMap::new(),
            used: HashMap::new(),
            tested: HashMap::new(),
        };
        for file in &hindsight.scan.files {
            let bytes = fs::read(hindsight.checkout.join(&file.path))?;
            let source = String::from_utf8_lossy(&bytes).into_owned();
            let counts = if is_test(&file.path) {
                &mut sources.tested
            } else {
                &mut sources.used
            };
            let words: BTreeSet<&str> = source
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .collect();
            for word in words {
                *counts.entry(word.to_string()).or_default() += 1;
            }
            sources.by_path.insert(&file.path, source);
        }
        Ok(sources)
    }

    fn used_in(&self, f: &FunctionMetrics) -> u32 {
        self.used.get(f.short_name()).copied().unwrap_or(0)
    }

    fn tested_in(&self, f: &FunctionMetrics) -> u32 {
        self.tested.get(f.short_name()).copied().unwrap_or(0)
    }

    fn todos(&self, file: &FileMetrics, f: &FunctionMetrics) -> usize {
        self.by_path[file.path.as_str()]
            .lines()
            .skip(f.line - 1)
            .take(f.lines)
            .filter(|line| TODO_MARKERS.iter().any(|marker| line.contains(marker)))
            .count()
    }
}
