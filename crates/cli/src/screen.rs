//! Pieces of a picture made of text.

use crate::output::{print, say};
use anyhow::Result;
use codling_core::format_power;
use codling_pet::{SPRITE_SIZE, Sprite, render_terminal};
use std::io::{self, IsTerminal};

/// How many characters a full bar has.
const BAR_WIDTH: u64 = 20;
/// How many steps a sparkline shows.
const SPARKLINE_STEPS: usize = 20;

pub(crate) fn use_color() -> bool {
    io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty())
}

/// Puts text next to a picture, centered from top to bottom.
pub(crate) fn beside(sprite: &Sprite, color: bool, text: &[String]) -> Vec<String> {
    let picture = render_terminal(sprite, color);
    let blank = " ".repeat(SPRITE_SIZE);
    let above = picture.len().saturating_sub(text.len()) / 2;
    (0..picture.len().max(above + text.len()))
        .map(|i| {
            let left = picture.get(i).unwrap_or(&blank);
            let right = i.checked_sub(above).and_then(|i| text.get(i));
            let line = format!("  {left}   {}", right.map_or("", String::as_str));
            line.trim_end().to_string()
        })
        .collect()
}

/// A bar for a value from 0 to 1000.
pub(crate) fn bar(value: u64, color: bool) -> String {
    let full = (value * BAR_WIDTH / 1000) as usize;
    let (on, off) = ("█".repeat(full), "░".repeat(BAR_WIDTH as usize - full));
    let value_text = format_power(value);
    if !color {
        return format!("{on}{off} {value_text}");
    }
    let tint = match value {
        0..350 => "38;2;240;110;120",
        350..600 => "38;2;250;200;100",
        _ => "38;2;122;214;182",
    };
    format!("\x1b[{tint}m{on}{off}\x1b[0m {value_text}")
}

/// The last steps, stretched so small changes are visible.
pub(crate) fn sparkline(powers: &[u64]) -> String {
    const LEVELS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let recent = &powers[powers.len().saturating_sub(SPARKLINE_STEPS)..];
    let (Some(min), Some(max)) = (recent.iter().min(), recent.iter().max()) else {
        return String::new();
    };
    let level = |p: &u64| (p - min) * 7 / (max - min).max(1);
    recent.iter().map(|p| LEVELS[level(p) as usize]).collect()
}

/// The end of every screen: what someone can do about it, one step a line.
pub(crate) fn what_now(steps: &[(&str, String)]) -> Vec<String> {
    let width = steps
        .iter()
        .map(|(label, _)| label.len())
        .max()
        .unwrap_or(0);
    let steps = steps
        .iter()
        .map(|(label, step)| format!("  {label:<width$}   {step}"));
    std::iter::once("What now?".to_string())
        .chain(steps)
        .collect()
}

pub(crate) fn advise(advice: &[(&str, String)]) {
    say!();
    for line in what_now(advice) {
        say!("{line}");
    }
}

/// Prints a picture with space around it.
pub(crate) fn show(lines: &[String]) -> Result<()> {
    print(|out| {
        writeln!(out)?;
        for line in lines {
            writeln!(out, "{line}")?;
        }
        writeln!(out)?;
        Ok(())
    })
}
