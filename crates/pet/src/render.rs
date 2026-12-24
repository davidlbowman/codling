//! Turns sprites into text and pictures.

use crate::Sprite;
use codling_core::format_power;
use std::fmt::Write;

/// Lines of text, two pixels per character. Without color, only the shape.
pub fn render_terminal(sprite: &Sprite, color: bool) -> Vec<String> {
    let lines = sprite.rows.chunks(2).map(|pair| {
        let empty = vec![None; pair[0].len()];
        let below = pair.get(1).unwrap_or(&empty);
        let mut line = String::new();
        for (top, bottom) in pair[0].iter().zip(below) {
            let _ = match (top, bottom) {
                (None, None) => write!(line, " "),
                (Some(_), Some(_)) if !color => write!(line, "█"),
                (Some(_), None) if !color => write!(line, "▀"),
                (None, Some(_)) if !color => write!(line, "▄"),
                (Some((r, g, b)), None) => write!(line, "\x1b[38;2;{r};{g};{b}m▀\x1b[0m"),
                (None, Some((r, g, b))) => write!(line, "\x1b[38;2;{r};{g};{b}m▄\x1b[0m"),
                (Some((r, g, b)), Some((s, h, c))) => {
                    write!(line, "\x1b[38;2;{r};{g};{b};48;2;{s};{h};{c}m▀\x1b[0m")
                }
            };
        }
        line
    });
    lines.collect()
}

/// A card for a README, readable on light and dark pages.
pub fn render_svg(sprite: &Sprite, title: &str, power: u64, note: &str) -> String {
    let escape = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('"', "&quot;")
    };
    let (title, note) = (escape(title), escape(note));
    let mut pixels = String::new();
    for (y, row) in sprite.rows.iter().enumerate() {
        for (x, pixel) in row.iter().enumerate() {
            if let Some((r, g, b)) = pixel {
                let (x, y) = (12 + x * 4, 9 + y * 4);
                let _ = write!(
                    pixels,
                    "<rect x=\"{x}\" y=\"{y}\" width=\"4\" height=\"4\" fill=\"#{r:02x}{g:02x}{b:02x}\"/>"
                );
            }
        }
    }
    let bar = 200 * power / 1000;
    let shown = format_power(power);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"330\" height=\"90\" role=\"img\" \
         aria-label=\"{title}, power {shown} of 100\" shape-rendering=\"crispEdges\">\
         <rect width=\"330\" height=\"90\" rx=\"10\" fill=\"#1f1b2e\"/>{pixels}\
         <g font-family=\"ui-monospace,Menlo,Consolas,monospace\" fill=\"#f4f0ff\">\
         <text x=\"100\" y=\"30\" font-size=\"14\" font-weight=\"bold\">{title}</text>\
         <text x=\"100\" y=\"66\" font-size=\"11\">Power {shown}</text>\
         <text x=\"100\" y=\"80\" font-size=\"9\" fill=\"#b9b0d6\">{note}</text></g>\
         <rect x=\"100\" y=\"40\" width=\"200\" height=\"8\" rx=\"4\" fill=\"#3b3454\"/>\
         <rect x=\"100\" y=\"40\" width=\"{bar}\" height=\"8\" rx=\"4\" fill=\"#7ad6b6\"/></svg>\n"
    )
}
