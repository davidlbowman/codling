//! Writes results to the terminal.

use anyhow::Result;
use serde::Serialize;
use std::fmt::Display;
use std::io::{self, BufWriter, Write};

pub(crate) type Out<'a> = &'a mut dyn Write;

/// Collects what `write` writes and prints it in one go.
pub(crate) fn print(write: impl FnOnce(Out) -> Result<()>) -> Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    write(&mut out)?;
    out.flush()?;
    Ok(())
}

/// Prints a line. Unlike `println!`, it does not crash when nobody reads the
/// output anymore, as in `codling | head`, so work that has started can finish.
macro_rules! say {
    () => {
        $crate::output::write_line(format_args!(""))
    };
    ($($words:tt)*) => {
        $crate::output::write_line(format_args!($($words)*))
    };
}
pub(crate) use say;

pub(crate) fn write_line(line: std::fmt::Arguments) {
    #[expect(
        clippy::let_underscore_must_use,
        reason = "nobody may be reading anymore"
    )]
    let _ = writeln!(io::stdout().lock(), "{line}");
}

/// Replaces the line that is on screen now.
pub(crate) fn redraw_line(line: &str) {
    let mut out = io::stdout().lock();
    #[expect(
        clippy::let_underscore_must_use,
        reason = "nobody may be reading anymore"
    )]
    let _ = write!(out, "\r\x1b[K{line}").and_then(|()| out.flush());
}

/// Compact, for output that can be hundreds of megabytes.
pub(crate) fn print_json_line(value: &impl Serialize) -> Result<()> {
    print(|out| {
        serde_json::to_writer(&mut *out, value).map_err(io::Error::from)?;
        writeln!(out)?;
        Ok(())
    })
}

pub(crate) fn print_json(value: &impl Serialize) -> Result<()> {
    print(|out| {
        serde_json::to_writer_pretty(&mut *out, value).map_err(io::Error::from)?;
        writeln!(out)?;
        Ok(())
    })
}

/// Writes one line for each of the first `top` items, then how many are left.
pub(crate) fn write_first<L: Display>(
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

pub(crate) fn places(count: usize) -> String {
    let noun = if count == 1 { "place" } else { "places" };
    format!("{count} {noun}")
}
