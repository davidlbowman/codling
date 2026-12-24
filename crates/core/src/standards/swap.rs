//! Puts one name in the place of another, wherever code uses it.

use super::names::{Binding, Index, NamedFile, Target, Use};
use super::rewrite::with_import;
use super::standard::{Finder, Standard};
use crate::Language;
use crate::source::parse;
use std::collections::BTreeSet;
use std::ops::Range;

/// The file with the new names, and how many places moved. Nothing if there was
/// nothing to move, or if the result would not parse.
pub(super) fn swap(
    standard: &Standard,
    index: &Index,
    file: &NamedFile,
    source: &str,
) -> Option<(String, usize)> {
    let mut swaps = Swaps::default();
    for way in standard.old_ways() {
        let (Finder::Name(old), Some((text, new))) = (&way.finder, &way.swap) else {
            continue;
        };
        let found = index.find(file, old).into_iter();
        for found in found.filter(|f| standard.includes_tests() || !f.name.in_test) {
            match &found.name.import {
                Some(import) => swaps.remove_import(source, import, found.beyond),
                None => swaps.rename(&found, text, new, index.binding(file, found.name, new)),
            }
        }
    }
    let moved = swaps.edits.len();
    if moved == 0 {
        return None;
    }
    let language = Language::from_path(&file.path)?;
    let mut text = replace(source, swaps.edits);
    for import in &swaps.imports {
        text = with_import(text, import, language)?;
    }
    let is_broken = |text: &str| {
        parse(language, text.as_bytes()).is_none_or(|tree| tree.root_node().has_error())
    };
    (is_broken(source) || !is_broken(&text)).then_some((text, moved))
}

/// What has to change in a file.
#[derive(Default)]
struct Swaps {
    /// One for each place.
    edits: Vec<(Range<usize>, String)>,
    /// Lines that the new names need.
    imports: BTreeSet<String>,
}

impl Swaps {
    /// Something else can use an import of a part, or one that is shared.
    fn remove_import(&mut self, source: &str, import: &Range<usize>, beyond: usize) {
        if beyond == 0 && !import.is_empty() {
            let range = with_separator(source, import.clone());
            self.edits.push((range, String::new()));
        }
    }

    /// `Old::new` becomes `New::new`.
    fn rename(&mut self, found: &Use, text: &str, new: &Target, binding: Binding) {
        let path = &found.name.path;
        let Some(first_kept) = path.len().checked_sub(found.beyond) else {
            return;
        };
        let short = match binding {
            Binding::Taken => text,
            Binding::Known => new.last(),
            Binding::Free => {
                self.imports.insert(format!("use {text};"));
                new.last()
            }
        };
        let rest = path[first_kept..].iter().map(String::as_str);
        let parts: Vec<&str> = std::iter::once(short).chain(rest).collect();
        self.edits
            .push((found.name.range.clone(), parts.join("::")));
    }
}

/// Also the comma after it, or the end of its line.
fn with_separator(source: &str, range: Range<usize>) -> Range<usize> {
    let after = &source[range.end..];
    let is_part = |c: &char| matches!(c, ',' | ' ');
    let mut end = range.end + after.chars().take_while(is_part).count();
    if source[end..].starts_with('\n')
        && (range.start == 0 || source[..range.start].ends_with('\n'))
    {
        end += 1;
    }
    range.start..end
}

fn replace(source: &str, mut edits: Vec<(Range<usize>, String)>) -> String {
    edits.sort_by_key(|(range, _)| (range.start, range.end));
    let mut text = String::new();
    let mut end = 0;
    for (range, new) in edits {
        if range.start < end {
            continue;
        }
        text.push_str(&source[end..range.start]);
        text.push_str(&new);
        end = range.end;
    }
    text + &source[end..]
}
