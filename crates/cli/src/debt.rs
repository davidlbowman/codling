use crate::{open, print_json, stdout};
use anyhow::Result;
use codling_core::{Assessment, Debts, Kind, SCHEMA_VERSION, Settings, power, scan_with};
use serde::Serialize;
use std::io::Write;
use std::path::Path;

#[derive(Serialize)]
struct Output {
    schema_version: u32,
    power: u64,
    lines: usize,
    debt: Debts,
    items: Vec<Item>,
}

#[derive(Serialize)]
struct Item {
    kind: Kind,
    path: String,
    name: String,
    debt: u64,
}

/// Shows all debt by kind.
pub fn run(path: &Path, json: bool, top: usize) -> Result<()> {
    let root = open(path)?;
    let settings = Settings::read(&root)?;
    let scan = scan_with(&root, &settings)?;
    let found = Assessment::new(&scan, &settings.limits);
    let debt = found.debts();
    let power = power(&debt, found.lines);
    let mut out = stdout();
    if json {
        let mut items: Vec<Item> = found
            .items()
            .into_iter()
            .map(|((kind, path, name), debt)| Item {
                kind,
                path,
                name,
                debt,
            })
            .collect();
        items.sort_by_key(|i| std::cmp::Reverse(i.debt));
        return print_json(&Output {
            schema_version: SCHEMA_VERSION,
            power,
            lines: found.lines,
            debt,
            items,
        });
    }
    writeln!(
        out,
        "Power {} of 100, from {} lines of code",
        crate::tenths(power),
        found.lines
    )?;

    let mut worst: Vec<_> = found.tangled.iter().collect();
    worst.sort_by_key(|s| std::cmp::Reverse(found.limits.debt(s.function)));
    let share = |kind| 100 * debt.of(kind) / debt.total().max(1);
    writeln!(
        out,
        "\nTangled   {} functions, {}% of all debt",
        worst.len(),
        share(Kind::Tangled)
    )?;
    for s in worst.iter().take(top) {
        let f = s.function;
        writeln!(
            out,
            "  {}:{}  {}  complexity {}, {} lines",
            s.path,
            f.line,
            f.name,
            f.tangle(),
            f.own_lines
        )?;
    }
    writeln!(
        out,
        "\nCopied    {} groups, {}% of all debt",
        found.copied.len(),
        share(Kind::Copied)
    )?;
    for group in found.copied.iter().take(top) {
        let first = &group.spots[0];
        writeln!(
            out,
            "  {} copies, {} extra lines  {}:{}  {}",
            group.spots.len(),
            group.extra_lines(),
            first.path,
            first.function.line,
            first.function.name
        )?;
    }
    writeln!(
        out,
        "\nCircular  {} knots, {}% of all debt",
        found.circular.len(),
        share(Kind::Circular)
    )?;
    for cycle in found.circular.iter().take(top) {
        let way: Vec<&str> = cycle.steps.iter().map(|s| s.path.as_str()).collect();
        writeln!(
            out,
            "  {} files, such as {} -> {}",
            cycle.files.len(),
            way.join(" -> "),
            way[0]
        )?;
    }
    writeln!(
        out,
        "\nUnused    {} functions, {}% of all debt",
        found.unused.len(),
        share(Kind::Unused)
    )?;
    for s in found.unused.iter().take(top) {
        writeln!(out, "  {}:{}  {}", s.path, s.function.line, s.function.name)?;
    }
    out.flush()?;
    Ok(())
}
