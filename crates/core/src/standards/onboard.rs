//! Finds out which standards of the library fit a codebase.

use super::library::LIBRARY;
use super::standard::Standard;
use super::{Place, STANDARDS_DIRECTORY, Standards, Way, standard_path};
use crate::paths::{is_test, package_of, split, stem};
use crate::{Language, Settings};
use rayon::prelude::*;
use rustc_hash::FxHashSet;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

const HOME: &str = "<home>";
/// Files that stand for the whole directory they are in.
const DIRECTORY_FILES: [&str; 4] = ["lib", "mod", "index", "__init__"];

/// What a standard of the library would mean for a codebase.
pub struct Offer {
    pub name: &'static str,
    pub fit: Fit,
}

pub enum Fit {
    /// It can be written down like this, and has this many old places.
    Fits { text: String, left: usize },
    /// The job is done in so many places that only a person can say where it
    /// belongs.
    Scattered { places: usize, files: usize },
    /// Nothing here does this job.
    Unused,
    /// The tool that finds its places does not work here.
    Unchecked,
}

/// Tries every standard that is for a language of this codebase, by name.
///
/// `lint` finds the places that need another tool, or nothing if that tool does
/// not work here.
pub fn offers(
    root: &Path,
    settings: &Settings,
    lint: impl FnOnce(&Standards) -> Option<Vec<Place>>,
) -> io::Result<Vec<Offer>> {
    let code = Code::read(root, settings)?;
    let is_offered = |(name, _): &&(&str, &str)| {
        let group = name.split_once('-').map_or(*name, |(group, _)| group);
        code.groups.contains(group)
    };
    let library: Vec<&(&str, &str)> = LIBRARY.iter().filter(is_offered).collect();
    // Without exceptions, to find every place that does the job now.
    let everywhere = |(name, text): &&(&str, &str)| {
        let text = text.replace(&format!("{HOME:?}"), "");
        Standard::parse(name, &text.replace(HOME, "nothing"))
    };
    let all: Vec<io::Result<Standard>> = library.par_iter().map(everywhere).collect();
    let standards = Standards {
        all: all.into_iter().collect::<io::Result<_>>()?,
    };
    let mut places = standards.places(root, settings)?;
    let linted = lint(&standards);
    let is_linted = linted.is_some();
    places.extend(linted.into_iter().flatten());
    let mut files: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for place in places {
        let counts = files.entry(place.standard).or_default();
        *counts.entry(place.path).or_default() += 1;
    }
    let none = BTreeMap::new();
    let offer = |((name, text), standard): (&&(&'static str, &str), &Standard)| Offer {
        name,
        fit: match standard.ways.iter().any(Way::is_lint) && !is_linted {
            true => Fit::Unchecked,
            false => code.fit(text, files.get(*name).unwrap_or(&none)),
        },
    };
    Ok(library.iter().zip(&standards.all).map(offer).collect())
}

/// Does this standard still have to know the one place that may do its job?
pub fn needs_home(text: &str) -> bool {
    text.contains(HOME)
}

/// `homes` are paths from the root of the repo.
pub fn with_homes(text: &str, homes: &[String]) -> String {
    let homes = homes.iter();
    let homes = homes.map(|home| home.trim_start_matches("./").trim_matches('/'));
    let homes: Vec<&str> = homes.collect();
    // Without a `/`, a pattern would match that name in any directory.
    let pattern = |home: &&str| match home.contains('/') {
        true => format!("{home:?}"),
        false => format!("\"/{home}\""),
    };
    let patterns: Vec<String> = homes.iter().map(pattern).collect();
    text.replace(&format!("{HOME:?}"), &patterns.join(", "))
        .replace(HOME, &homes.join(" and "))
}

/// Writes a standard into a codebase, with a note of where it is from. The first
/// origin stays, because that is who to ask about it.
pub fn write_standard(root: &Path, name: &str, text: &str, from: &str) -> io::Result<()> {
    let text = match Standard::parse(name, text)?.from {
        Some(_) => text.to_string(),
        None => format!("from = {from:?}\n{}", text.trim_start()),
    };
    std::fs::create_dir_all(root.join(STANDARDS_DIRECTORY))?;
    std::fs::write(standard_path(root, name), text)
}

/// The files that people wrote, without tests.
struct Code {
    paths: Vec<String>,
    packages: Vec<String>,
    /// Which parts of the library are about their languages.
    groups: BTreeSet<&'static str>,
}

impl Code {
    fn read(root: &Path, settings: &Settings) -> io::Result<Self> {
        let (paths, packages) = crate::scan::read_disk(root, settings, |path, _| path.to_string())?;
        let paths: Vec<String> = paths.into_iter().filter(|p| !is_test(p)).collect();
        let languages = paths.iter().filter_map(Language::from_path);
        let languages: BTreeSet<Language> = languages.collect();
        let rules = languages.into_iter().filter_map(Language::rules);
        Ok(Self {
            groups: rules.flat_map(|r| r.library).copied().collect(),
            paths,
            packages,
        })
    }

    /// `files` has the places in each file.
    fn fit(&self, text: &str, files: &BTreeMap<String, usize>) -> Fit {
        let places = files.values().sum();
        if !needs_home(text) {
            return Fit::Fits {
                text: text.to_string(),
                left: places,
            };
        }
        if places == 0 {
            return Fit::Unused;
        }
        let paths: Vec<&str> = files.keys().map(String::as_str).collect();
        match self.home_of(&paths) {
            Some(home) => Fit::Fits {
                text: with_homes(text, &[home]),
                left: 0,
            },
            None => Fit::Scattered {
                places,
                files: files.len(),
            },
        }
    }

    /// The smallest part of the codebase that has all of these files. None if
    /// that says little, because it is most of the code.
    fn home_of(&self, files: &[&str]) -> Option<String> {
        let home = match files {
            [file] if !DIRECTORY_FILES.contains(&stem(file)) => (*file).to_string(),
            files => common_directory(files)?,
        };
        let is_inside = |path: &&String| {
            let rest = path.strip_prefix(&home);
            rest.is_some_and(|r| r.is_empty() || r.starts_with('/'))
        };
        let packages: FxHashSet<&str> = self.packages.iter().map(String::as_str).collect();
        let own = package_of(files[0], &packages);
        let is_elsewhere = |path: &str| package_of(path, &packages) != own;
        if files.iter().any(|file| is_elsewhere(file)) {
            return None;
        }
        let (inside, outside): (Vec<&String>, Vec<&String>) =
            self.paths.iter().partition(is_inside);
        let is_part =
            outside.len() >= inside.len() || outside.iter().any(|path| is_elsewhere(path));
        is_part.then_some(home)
    }
}

/// None if they have nothing in common but the root.
fn common_directory(files: &[&str]) -> Option<String> {
    let mut directories = files.iter().map(|f| split(f).0.split('/'));
    let mut common: Vec<&str> = directories.next()?.collect();
    for directory in directories {
        let same = common.iter().zip(directory).take_while(|(a, b)| *a == b);
        let same = same.count();
        common.truncate(same);
    }
    let common = common.join("/");
    (!common.is_empty()).then_some(common)
}
