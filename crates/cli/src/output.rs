//! Writes results to the terminal.

use anyhow::Result;
use serde::Serialize;
use std::fmt::Display;
use std::io::{self, BufWriter, Write};

pub type Out<'a> = &'a mut dyn Write;

/// Collects what `write` writes and prints it in one go.
pub fn print(write: impl FnOnce(Out) -> Result<()>) -> Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    write(&mut out)?;
    out.flush()?;
    Ok(())
}

/// Compact, for output that can be hundreds of megabytes.
pub fn print_json_line(value: &impl Serialize) -> Result<()> {
    print(|out| {
        serde_json::to_writer(&mut *out, value).map_err(io::Error::from)?;
        writeln!(out)?;
        Ok(())
    })
}

pub fn print_json(value: &impl Serialize) -> Result<()> {
    print(|out| {
        serde_json::to_writer_pretty(&mut *out, value).map_err(io::Error::from)?;
        writeln!(out)?;
        Ok(())
    })
}

/// Writes one line for each of the first `top` items, then how many are left.
pub fn write_first<L: Display>(
    out: Out,
    top: usize,
    lines: impl ExactSizeIterator<Item = L>,
) -> Result<()> {
    let left = lines.len().saturating_sub(top);
    for line in lines.take(top) {
        writeln!(out, "  {line}")?;
    }
    if left > 0 {
        writeln!(out, "  and {left} more")?;
    }
    Ok(())
}

pub fn places(count: usize) -> String {
    let noun = if count == 1 { "place" } else { "places" };
    format!("{count} {noun}")
}
