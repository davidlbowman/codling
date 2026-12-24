//! Reads which lines the tests ran, from LCOV or Go cover profiles.

use crate::{FunctionMetrics, Scan};
use rustc_hash::FxHashMap;
use rustc_hash::FxHashSet;
use std::collections::BTreeMap;
use std::io;
use std::ops::RangeInclusive;
use std::path::Path;

#[derive(Debug, Default)]
pub struct Coverage {
    /// For each file, lines that can run and whether they did.
    files: FxHashMap<String, BTreeMap<usize, bool>>,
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
        let known: FxHashSet<&str> = scan.files.iter().map(|f| f.path.as_str()).collect();
        let mut coverage = Self::default();
        // LCOV names a file once, before its lines.
        let mut lcov_file = None;
        for line in text.lines() {
            if let Some(path) = line.strip_prefix("SF:") {
                lcov_file = locate(path, &known);
            } else if let Some(data) = line.strip_prefix("DA:") {
                if let (Some(path), Some((line, ran))) = (lcov_file, lcov_line(data)) {
                    coverage.mark(path, line..=line, ran);
                }
            } else if let Some((path, lines, ran)) = go_block(line)
                && let Some(path) = locate(path, &known)
            {
                coverage.mark(path, lines, ran);
            }
        }
        coverage
    }

    fn mark(&mut self, path: &str, lines: RangeInclusive<usize>, ran: bool) {
        let file = self.files.entry(path.to_string()).or_default();
        for line in lines {
            *file.entry(line).or_default() |= ran;
        }
    }

    /// Share of the function's lines that tests ran, in percent. `None` if the
    /// report does not know the function.
    pub fn of(&self, path: &str, function: &FunctionMetrics) -> Option<u8> {
        let lines = self.files.get(path)?;
        let (mut ran, mut all) = (0, 0);
        for (_, hit) in lines.range(function.line..=function.last_line()) {
            all += 1;
            ran += usize::from(*hit);
        }
        (all > 0).then(|| (100 * ran / all) as u8)
    }
}

/// Reports use absolute paths or module names, so match the end of the path.
fn locate<'a>(path: &str, known: &FxHashSet<&'a str>) -> Option<&'a str> {
    let path = path.trim().replace('\\', "/");
    let mut rest = path.trim_start_matches("./");
    loop {
        if let Some(found) = known.get(rest) {
            return Some(found);
        }
        rest = rest.split_once('/')?.1;
    }
}

/// `<line>,<hits>`
fn lcov_line(data: &str) -> Option<(usize, bool)> {
    let mut parts = data.split(',');
    Some((parts.next()?.parse().ok()?, parts.next()? != "0"))
}

/// `example.com/shop/cart.go:12.30,15.2 3 1`
fn go_block(line: &str) -> Option<(&str, RangeInclusive<usize>, bool)> {
    let (path, rest) = line.rsplit_once(':')?;
    let mut parts = rest.split(' ');
    let (start, end) = parts.next()?.split_once(',')?;
    let row = |position: &str| position.split_once('.')?.0.parse().ok();
    let ran = parts.nth(1)? != "0";
    path.ends_with(".go")
        .then_some((path, row(start)?..=row(end)?, ran))
}
