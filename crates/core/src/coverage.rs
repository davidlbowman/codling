//! Reads which lines the tests ran, from LCOV or Go cover profiles.

use crate::{FunctionMetrics, Scan};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io;
use std::path::Path;

#[derive(Debug, Default)]
pub struct Coverage {
    /// For each file, lines that can run and whether they did.
    files: HashMap<String, BTreeMap<usize, bool>>,
}

impl Coverage {
    pub fn read(report: &Path, scan: &Scan) -> io::Result<Self> {
        let text = std::fs::read_to_string(report)?;
        let coverage = Self::parse(&text, scan);
        if coverage.files.is_empty() {
            return Err(io::Error::other(format!(
                "{} covers no file in this repo. Codling reads LCOV and Go cover profiles",
                report.display()
            )));
        }
        Ok(coverage)
    }

    pub fn parse(text: &str, scan: &Scan) -> Self {
        let known: HashSet<&str> = scan.files.iter().map(|f| f.path.as_str()).collect();
        let mut coverage = Self::default();
        let mut mark = |path: &str, lines: std::ops::RangeInclusive<usize>, ran: bool| {
            let file = match coverage.files.get_mut(path) {
                Some(file) => file,
                None => coverage.files.entry(path.to_string()).or_default(),
            };
            for line in lines {
                *file.entry(line).or_default() |= ran;
            }
        };
        let mut current = None;
        for line in text.lines() {
            if let Some(path) = line.strip_prefix("SF:") {
                current = locate(path, &known);
            } else if let Some(data) = line.strip_prefix("DA:") {
                let mut parts = data.split(',');
                if let (Some(path), Some(Ok(line)), Some(hits)) =
                    (current, parts.next().map(str::parse), parts.next())
                {
                    mark(path, line..=line, hits != "0");
                }
            } else if let Some((path, start, end, ran)) = go_block(line)
                && let Some(path) = locate(path, &known)
            {
                mark(path, start..=end, ran);
            }
        }
        coverage
    }

    /// Share of the function's lines that tests ran, in percent. `None` if the
    /// report does not know the function.
    pub fn of(&self, path: &str, function: &FunctionMetrics) -> Option<u8> {
        let lines = self.files.get(path)?;
        let span = function.line..function.line + function.lines;
        let (mut ran, mut all) = (0, 0);
        for (_, hit) in lines.range(span) {
            all += 1;
            ran += usize::from(*hit);
        }
        (all > 0).then(|| (100 * ran / all) as u8)
    }
}

/// Reports use absolute paths or module names, so match the end of the path.
fn locate<'a>(path: &str, known: &HashSet<&'a str>) -> Option<&'a str> {
    let path = path.trim().replace('\\', "/");
    let mut rest = path.trim_start_matches("./");
    loop {
        if let Some(found) = known.get(rest) {
            return Some(found);
        }
        rest = rest.split_once('/')?.1;
    }
}

/// `example.com/shop/cart.go:12.30,15.2 3 1`
fn go_block(line: &str) -> Option<(&str, usize, usize, bool)> {
    let (path, rest) = line.rsplit_once(':')?;
    let mut parts = rest.split(' ');
    let (start, end) = parts.next()?.split_once(',')?;
    let row = |s: &str| s.split_once('.')?.0.parse().ok();
    let ran = parts.nth(1)? != "0";
    path.ends_with(".go")
        .then_some((path, row(start)?, row(end)?, ran))
}
