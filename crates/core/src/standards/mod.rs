//! What a codebase decided to do one way. Each standard is a file in
//! `codling/`, so adding or deleting that file adds or drops it.
//!
//! Going against one does not change power, because a standard is a choice and
//! debt is not.

mod library;
mod lints;
mod names;
mod onboard;
mod pattern;
mod rewrite;
mod search_path;
mod standard;
mod swap;

pub use library::LIBRARY;
pub use lints::LintFinding;
pub use onboard::{Fit, Offer, needs_home, offers, with_homes, write_standard};
pub use rewrite::Rewritten;
pub use standard::{Standard, Way};

use crate::git::git;
use crate::languages::{Layout, NameRules, first_line};
use crate::paths::is_test;
use crate::scan::{read_commit, read_disk};
use crate::source::parse;
use crate::{Language, Settings};
use names::{Indexes, NamedFile, Target};
use pattern::{File, Match, Together};
use rayon::prelude::*;
use rustc_hash::FxHashSet;
use serde::Serialize;
use standard::Finder;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

pub const STANDARDS_DIRECTORY: &str = "codling";

/// Every standard of a codebase, by name.
#[derive(Debug, Default)]
pub struct Standards {
    pub all: Vec<Standard>,
}

/// A place that uses something a standard knows.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Place {
    pub standard: String,
    pub way: String,
    pub path: String,
    pub line: usize,
}

/// How many places still go against a standard, in two versions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StandardChange {
    pub standard: String,
    pub before: usize,
    pub after: usize,
}

impl Standards {
    pub fn read(root: &Path) -> io::Result<Self> {
        let files = standard_files(&root.join(STANDARDS_DIRECTORY))?;
        let read = |(name, text): (String, String)| Standard::parse(&name, &text);
        // Getting queries ready takes longer than searching a small codebase. All of
        // them first, so that the same one is always named when several are wrong.
        let all: Vec<io::Result<Standard>> = files.into_par_iter().map(read).collect();
        let all = all.into_iter().collect::<io::Result<_>>()?;
        Ok(Self { all })
    }

    pub fn find(&self, name: &str) -> Option<&Standard> {
        self.all.iter().find(|s| s.name == name)
    }

    /// Places in the files on disk, in order, without those that lints find.
    pub fn places(&self, root: &Path, settings: &Settings) -> io::Result<Vec<Place>> {
        if self.all.is_empty() {
            return Ok(Vec::new());
        }
        let together = self.together()?;
        let (files, packages) = read_disk(root, settings, |path, source| {
            self.search(&together, path, source)
        })?;
        self.refuse_foreign_names(&files)?;
        let manifests = manifests(&files, &packages, |path| {
            std::fs::read_to_string(root.join(path)).ok()
        });
        Ok(self.combine(files, &manifests))
    }

    /// Places in a commit. The standards are still the current ones, so a new
    /// direction holds right away.
    pub fn places_in_commit(
        &self,
        root: &Path,
        commit: &str,
        settings: &Settings,
    ) -> io::Result<Vec<Place>> {
        if self.all.is_empty() {
            return Ok(Vec::new());
        }
        let together = self.together()?;
        let (files, packages) = read_commit(root, commit, settings, |path, source| {
            self.search(&together, path, source)
        })?;
        let manifests = manifests(&files, &packages, |path| {
            git(root, &["show", &format!("{commit}:{path}")]).ok()
        });
        Ok(self.combine(files, &manifests))
    }

    /// Old code that can move to the chosen way without an agent, moved. Nothing
    /// is written.
    pub fn rewrite(
        &self,
        name: &str,
        root: &Path,
        settings: &Settings,
    ) -> io::Result<Vec<Rewritten>> {
        let Some(standard) = self.find(name) else {
            return Ok(Vec::new());
        };
        let together = self.together()?;
        let (files, packages) = read_disk(root, settings, |path, source| {
            let text = std::str::from_utf8(source).ok().map(str::to_string);
            (self.search(&together, path, source), text)
        })?;
        let (found, texts): (Vec<Found>, Vec<Option<String>>) = files.into_iter().unzip();
        let manifests = manifests(&found, &packages, |path| {
            std::fs::read_to_string(root.join(path)).ok()
        });
        let (paths, named): (Vec<_>, Vec<_>) = found.into_iter().map(|f| (f.path, f.named)).unzip();
        let named: Vec<NamedFile> = named.into_iter().flatten().collect();
        let indexes = Indexes::new(&named, &manifests);
        let move_file = |(path, text): (String, Option<String>)| {
            let text = text.filter(|_| standard.applies_to(&path, is_test(&path)))?;
            let file = named.iter().find(|f| f.path == path);
            let swapped =
                file.and_then(|file| swap::swap(standard, indexes.of(file)?, file, &text));
            let (text, swapped) = swapped.unwrap_or((text, 0));
            let rewritten = rewrite::rewrite(standard, Language::from_path(&path)?, &text);
            let (text, rewritten) = rewritten.unwrap_or((text, 0));
            let moved = swapped + rewritten;
            (moved > 0).then_some(Rewritten { path, text, moved })
        };
        Ok(paths.into_iter().zip(texts).filter_map(move_file).collect())
    }

    /// `Math.random` could be from many languages. Without this, a rule about it would
    /// find nothing for good, and look as if it holds.
    fn refuse_foreign_names(&self, files: &[Found]) -> io::Result<()> {
        let is_foreign = |way: &&Way| match &way.finder {
            Finder::Name(target) => target.rules().is_some_and(|rules| {
                let has_code = |found: &Found| found.named_by(rules);
                rules.is_ambiguous && !files.iter().any(has_code)
            }),
            _ => false,
        };
        for standard in &self.all {
            if let Some(way) = standard.ways.iter().find(is_foreign) {
                return Err(io::Error::other(format!(
                    "standard {}: {} can only be followed in Python so far, and there is none \
                     here. For other languages, describe the code in [find.NAME]",
                    standard.name, way.name
                )));
            }
        }
        Ok(())
    }

    fn together(&self) -> io::Result<Together<'_>> {
        let ways = self.all.iter().flat_map(|s| &s.ways);
        Together::new(ways.filter_map(Way::pattern).collect())
    }

    /// Every name that some standard is about.
    fn targets(&self) -> impl Iterator<Item = &Target> {
        let ways = self.all.iter().flat_map(|s| &s.ways);
        ways.filter_map(|way| match &way.finder {
            Finder::Name(target) => Some(target),
            _ => None,
        })
    }

    /// Everything that can be said about a file without knowing the others.
    fn search(&self, together: &Together, path: &str, source: &[u8]) -> Found {
        let mut found = Found {
            path: path.to_string(),
            places: Vec::new(),
            named: None,
        };
        let Some(language) = Language::from_path(path) else {
            return found;
        };
        let names = language.rules().and_then(|r| r.names.as_ref());
        let names = names.filter(|rules| {
            let extension = path.rsplit_once('.').map_or("", |(_, extension)| extension);
            rules.extensions.contains(&extension) && self.targets().any(|t| t.is_for(rules))
        });
        let in_tests = is_test(path);
        let applies = |standard: &&Standard| standard.applies_to(path, in_tests);
        if names.is_none() && !self.all.iter().any(|s| applies(&s)) {
            return found;
        }
        let Some(tree) = parse(language, source) else {
            return found;
        };
        let file = File::new(tree.root_node(), language, source);
        let mut by_pattern = together.find(&file).into_iter();
        for standard in &self.all {
            let applies = applies(&standard);
            // Code that is wrong in two ways is still one place to change.
            let mut seen = FxHashSet::default();
            for way in standard.ways.iter().filter(|w| w.pattern().is_some()) {
                let matches = by_pattern.next().unwrap_or_default();
                if !applies {
                    continue;
                }
                let is_banned = !standard.is_open && standard.chosen.as_ref() != Some(&way.name);
                let counts = |m: &Match| !is_banned || seen.insert(m.node.id());
                let matches = matches.into_iter().filter(counts);
                let lines = matches.map(|m| first_line(m.node));
                let places = lines.map(|l| place(standard, way, path, l));
                found.places.extend(places);
            }
        }
        // Names lead through any file, also those that no standard is about.
        found.named = names.map(|rules| NamedFile {
            path: path.to_string(),
            rules,
            outline: (rules.outline)(tree.root_node(), source),
        });
        found
    }

    fn combine(&self, files: Vec<Found>, manifests: &BTreeMap<String, String>) -> Vec<Place> {
        let mut places = Vec::new();
        let mut named = Vec::new();
        for file in files {
            places.extend(file.places);
            named.extend(file.named);
        }
        let indexes = Indexes::new(&named, manifests);
        let find = |file: &NamedFile| self.search_names(&indexes, file);
        let by_name: Vec<Vec<Place>> = named.par_iter().map(find).collect();
        places.extend(by_name.into_iter().flatten());
        places.sort();
        places
    }

    fn search_names(&self, indexes: &Indexes, file: &NamedFile) -> Vec<Place> {
        let in_tests = is_test(&file.path);
        let mut places = Vec::new();
        let applies = |s: &&Standard| s.applies_to(&file.path, in_tests);
        let standards: Vec<&Standard> = self.all.iter().filter(applies).collect();
        let Some(index) = indexes.of(file).filter(|_| !standards.is_empty()) else {
            return places;
        };
        let names = index.look_up(file);
        for standard in standards {
            for way in &standard.ways {
                let Finder::Name(target) = &way.finder else {
                    continue;
                };
                let names = names.find(target).into_iter();
                let names = names.map(|found| found.name);
                let names = names.filter(|n| standard.includes_tests() || !n.in_test);
                places.extend(names.map(|n| place(standard, way, &file.path, n.line)));
            }
        }
        places
    }

    /// Standards with more or fewer old places than before. Counts, not places,
    /// so that moving code changes nothing.
    pub fn compare(&self, before: &[Place], after: &[Place]) -> Vec<StandardChange> {
        let count = |standard: &Standard, places: &[Place]| {
            let is_old = |p: &&Place| {
                p.standard == standard.name && standard.old_ways().any(|way| way.name == p.way)
            };
            places.iter().filter(is_old).count()
        };
        let changes = self.all.iter().map(|standard| StandardChange {
            standard: standard.name.clone(),
            before: count(standard, before),
            after: count(standard, after),
        });
        changes.filter(|c| c.before != c.after).collect()
    }
}

/// What was found in one file.
struct Found {
    path: String,
    places: Vec<Place>,
    named: Option<NamedFile>,
}

impl Found {
    fn named_by(&self, rules: &NameRules) -> bool {
        let named = self.named.as_ref();
        named.is_some_and(|named| named.rules.separator == rules.separator)
    }
}

fn place(standard: &Standard, way: &Way, path: &str, line: usize) -> Place {
    Place {
        standard: standard.name.clone(),
        way: way.name.clone(),
        path: path.to_string(),
        line,
    }
}

/// The manifest of each package, by directory. They say what packages are called
/// in code, so nothing is read if no standard is about names.
fn manifests(
    files: &[Found],
    packages: &[String],
    read: impl Fn(&str) -> Option<String> + Sync,
) -> BTreeMap<String, String> {
    if files.iter().all(|f| f.named.is_none()) {
        return BTreeMap::new();
    }
    let names: BTreeSet<&str> = Language::all_rules()
        .filter(|rules| {
            let layout = rules.names.as_ref().map(|names| names.layout);
            matches!(layout, Some(Layout::Packages { .. }))
        })
        .flat_map(|rules| rules.manifests.iter().copied())
        .collect();
    let read = |directory: &String| {
        let path = |name: &&str| match directory.as_str() {
            "" => name.to_string(),
            directory => format!("{directory}/{name}"),
        };
        let text = names.iter().map(path).find_map(|path| read(&path))?;
        Some((directory.clone(), text))
    };
    packages.par_iter().filter_map(read).collect()
}

/// The file a standard is in.
pub fn standard_path(root: &Path, name: &str) -> PathBuf {
    root.join(STANDARDS_DIRECTORY).join(format!("{name}.toml"))
}

/// Names and contents of the standards in a directory, by name. Empty if there is
/// no such directory.
pub fn standard_files(directory: &Path) -> io::Result<BTreeMap<String, String>> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(e),
    };
    let mut files = BTreeMap::new();
    for entry in entries {
        let path = entry?.path();
        let is_standard = path.extension().is_some_and(|e| e == "toml");
        if let Some(name) = path.file_stem().filter(|_| is_standard) {
            let name = name.to_string_lossy().into_owned();
            files.insert(name, std::fs::read_to_string(&path)?);
        }
    }
    Ok(files)
}
