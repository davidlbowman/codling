//! Puts one name in the place of another, wherever code uses it.

use super::names::{Binding, Index, NamedFile, Target, Use};
use super::rewrite::with_import;
use super::standard::{Finder, Standard};
use crate::Language;
use crate::languages::NameRules;
use crate::source::parse;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

/// The file with the new names, and how many places moved. Nothing if there was
/// nothing to move, or if the result would not parse.
pub(super) fn swap(
    standard: &Standard,
    index: &Index,
    file: &NamedFile,
    source: &str,
) -> Option<(String, usize)> {
    let found = names_to_swap(standard, index, file, source);
    let mut swaps = Swaps::default();
    for (found, new) in found.values() {
        match &found.name.import {
            Some(import) => swaps.remove_import(source, import, found.beyond),
            None => swaps.rename(found, new, file.rules, |import| {
                index.binding(file, found.name, import)
            }),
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

/// Names with something to put in their place, by where they start.
fn names_to_swap<'a>(
    standard: &'a Standard,
    index: &'a Index,
    file: &'a NamedFile,
    source: &str,
) -> BTreeMap<usize, (Use<'a>, &'a Target)> {
    let names = index.look_up(file);
    // When two standards are about one name, such as `Old` and `Old::new`, the
    // one that says more about it wins.
    let mut found: BTreeMap<usize, (Use, &Target)> = BTreeMap::new();
    for way in standard.old_ways() {
        let (Finder::Name(old), Some(new)) = (&way.finder, &way.swap) else {
            continue;
        };
        for one in names.find(old) {
            let start = one.name.range.start;
            // Types in between, as in `Old::<u8>::new`, would get lost.
            let is_plain = !source[one.name.range.clone()].contains('<');
            let is_better =
                is_plain && found.get(&start).is_none_or(|(f, _)| one.beyond < f.beyond);
            if is_better && (standard.includes_tests() || !one.name.in_test) {
                found.insert(start, (one, new));
            }
        }
    }
    found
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

    /// Keeps the shape that people chose: `Old::new` becomes `New::new`, and only
    /// what has to be imported for that is.
    fn rename(
        &mut self,
        found: &Use,
        new: &Target,
        rules: &NameRules,
        binding: impl Fn(&Target) -> Binding,
    ) {
        let path = &found.name.path;
        let Some(written) = path.len().checked_sub(found.beyond) else {
            return;
        };
        let (import, after) = new.split_for(written);
        let is_in_full = written > after.len() + 1;
        let start = match binding(&import) {
            _ if is_in_full => import.text(),
            Binding::Taken => import.text(),
            Binding::Known => import.last().to_string(),
            Binding::Free => {
                let line = rules.import_line.map(|line| line(&import.text()));
                self.imports.extend(line);
                import.last().to_string()
            }
        };
        let rest = after.iter().chain(&path[written..]);
        let parts: Vec<&str> = std::iter::once(start.as_str())
            .chain(rest.map(String::as_str))
            .collect();
        self.edits
            .push((found.name.range.clone(), parts.join(rules.separator)));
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
