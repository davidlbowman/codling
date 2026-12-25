//! One standard: what is banned where, and what to use instead.

use super::lints::is_lint_name;
use super::names::Target;
use super::onboard::needs_home;
use super::pattern::{Pattern, PatternSource};
use super::rewrite::Rewrite;
use crate::Language;
use crate::settings::PathPatterns;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::io;

/// A standard as people write it, in a file of its own.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StandardSource {
    intent: String,
    from: Option<String>,
    #[serde(rename = "in", default)]
    within: Vec<String>,
    #[serde(default)]
    except: Vec<String>,
    #[serde(default)]
    tests: bool,
    #[serde(rename = "use")]
    chosen: Option<String>,
    #[serde(default)]
    ban: Vec<String>,
    #[serde(default)]
    options: Vec<String>,
    check: Option<String>,
    #[serde(default)]
    swap: BTreeMap<String, String>,
    #[serde(default)]
    find: BTreeMap<String, FindSource>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FindSource {
    languages: Vec<Language>,
    query: String,
    inside: Option<String>,
    #[serde(default)]
    contains: BTreeMap<String, String>,
    #[serde(default)]
    unless: BTreeMap<String, String>,
    #[serde(default)]
    allowed_per_function: usize,
    rewrite: Option<String>,
    import: Option<String>,
}

#[derive(Debug)]
pub struct Standard {
    /// The name of its file.
    pub name: String,
    /// What people agreed on and why, in their words. It has no effect on what
    /// counts.
    pub intent: String,
    /// Where it was copied from.
    pub from: Option<String>,
    /// Paths it is about, written as in `.gitignore`. All of them if empty.
    pub within: Vec<String>,
    pub except: Vec<String>,
    /// What to use. Missing if there is only something to avoid, or while nobody
    /// has decided.
    pub chosen: Option<String>,
    /// Nobody has decided between the ways yet, so all of them are fine.
    pub is_open: bool,
    /// A command that has to succeed.
    pub check: Option<String>,
    pub ways: Vec<Way>,
    within_patterns: PathPatterns,
    except_patterns: PathPatterns,
    /// Tests, demos and benchmarks are left out unless this is set.
    tests: bool,
}

/// Something that code can use.
#[derive(Debug)]
pub struct Way {
    /// Either a full name such as `std::time::Instant`, or that of a query.
    pub name: String,
    pub(super) finder: Finder,
    /// Another name that can stand in its place everywhere.
    pub(super) swap: Option<Target>,
}

#[derive(Debug)]
pub(super) enum Finder {
    Name(Target),
    Query(Box<Pattern>, Option<Rewrite>),
    /// Another tool finds it.
    Lint,
}

impl Way {
    /// What describes the code, if that is how it is found.
    pub(super) fn pattern(&self) -> Option<&Pattern> {
        match &self.finder {
            Finder::Query(pattern, _) => Some(pattern),
            Finder::Name(_) | Finder::Lint => None,
        }
    }

    /// Can Codling move it by itself?
    pub fn is_movable(&self) -> bool {
        self.swap.is_some() || matches!(self.finder, Finder::Query(_, Some(_)) | Finder::Lint)
    }
}

impl Standard {
    pub fn parse(name: &str, text: &str) -> io::Result<Self> {
        let fail = |message: String| io::Error::other(format!("standard {name}: {message}"));
        let source: StandardSource = toml::from_str(text).map_err(|e| fail(e.to_string()))?;
        if let Some(problem) = source.problem() {
            return Err(fail(problem));
        }
        let names = source
            .options
            .iter()
            .chain(&source.chosen)
            .chain(&source.ban);
        let ways = names.map(|way| source.way(way).map_err(|e| fail(format!("{way}: {e}"))));
        Ok(Self {
            name: name.to_string(),
            intent: source.intent.trim().to_string(),
            ways: ways.collect::<io::Result<_>>()?,
            is_open: !source.options.is_empty(),
            within_patterns: PathPatterns::new(&source.within)?,
            except_patterns: PathPatterns::new(&source.except)?,
            from: source.from,
            within: source.within,
            except: source.except,
            chosen: source.chosen,
            check: source.check,
            tests: source.tests,
        })
    }

    /// What people agreed on, to tell if someone changed that. How old code moves
    /// is not part of it.
    pub fn agreement(text: &str) -> io::Result<toml::Table> {
        let mut table: toml::Table = toml::from_str(text).map_err(io::Error::other)?;
        table.remove("from");
        table.remove("swap");
        if let Some(toml::Value::Table(found)) = table.get_mut("find") {
            for query in found.iter_mut().filter_map(|(_, v)| v.as_table_mut()) {
                query.remove("rewrite");
                query.remove("import");
            }
        }
        Ok(table)
    }

    /// What must not be used, now that something else was chosen.
    pub fn old_ways(&self) -> impl Iterator<Item = &Way> {
        let is_old = |w: &&Way| !self.is_open && self.chosen.as_ref() != Some(&w.name);
        self.ways.iter().filter(is_old)
    }

    pub(super) fn applies_to(&self, path: &str, is_test: bool) -> bool {
        (self.tests || !is_test)
            && (self.within.is_empty() || self.within_patterns.matches(path))
            && !self.except_patterns.matches(path)
    }

    pub(super) fn includes_tests(&self) -> bool {
        self.tests
    }
}

impl StandardSource {
    /// Every line has to do something.
    fn problem(&self) -> Option<String> {
        if self.intent.trim().is_empty() {
            return Some("say what it is for in `intent`, so people can agree on it".into());
        }
        if self.intent.trim().contains('\n') {
            return Some("`intent` has to fit on one line".into());
        }
        if self
            .except
            .iter()
            .chain([&self.intent])
            .any(|text| needs_home(text))
        {
            return Some("say which file or directory <home> is".into());
        }
        let is_decided = self.chosen.is_some() || !self.ban.is_empty();
        if !self.options.is_empty() && is_decided {
            return Some("`options` is for before deciding. Then it is `use` and `ban`".into());
        }
        if self.options.len() == 1 {
            return Some("one of the `options` is not a choice".into());
        }
        if self.options.is_empty() && self.ban.is_empty() && self.check.is_none() {
            return Some("it enforces nothing. Give it something to `ban`, or a `check`".into());
        }
        let mut names: Vec<&String> = self.options.iter().chain(&self.ban).collect();
        names.extend(&self.chosen);
        if let Some(twice) = names
            .iter()
            .enumerate()
            .find(|(i, n)| names[..*i].contains(n))
        {
            return Some(format!("{} is there twice", twice.1));
        }
        let mut unused = self.swap.keys().chain(self.find.keys());
        let unused = unused.find(|name| !names.contains(name))?;
        Some(format!(
            "{unused} has a `swap` or `find`, but is not in `use`, `ban` or `options`"
        ))
    }

    fn way(&self, name: &str) -> io::Result<Way> {
        let finder = match self.find.get(name) {
            Some(find) => find.finder(self.tests)?,
            None if is_lint_name(name) => Finder::Lint,
            None => Finder::Name(target(name)?),
        };
        let swap = self.swap.get(name).map(|new| target(new)).transpose()?;
        if let Some(new) = &swap {
            let can_import = |t: &Target| t.rules().is_some_and(|r| r.import_line.is_some());
            let is_same = |old: &Target| old.rules().is_some_and(|rules| new.is_for(rules));
            let can_swap = match &finder {
                Finder::Name(old) => is_same(old) && can_import(new),
                Finder::Query(..) | Finder::Lint => true,
            };
            if !can_swap {
                return Err(io::Error::other(
                    "Codling can only `swap` names in Rust so far. For other languages, find the \
                     code with a query that has a `rewrite`",
                ));
            }
        }
        Ok(Way {
            name: name.to_string(),
            finder,
            swap,
        })
    }
}

fn target(name: &str) -> io::Result<Target> {
    let message = "Codling can only follow full names in Rust and Python so far, such as \
                   std::time::Instant and os.environ, or sqlx::* and requests.* for a whole \
                   library. For anything else, describe the code in [find.NAME], or let another \
                   tool `check` it";
    Target::parse(name).ok_or_else(|| io::Error::other(message))
}

impl FindSource {
    fn finder(&self, include_tests: bool) -> io::Result<Finder> {
        let source = PatternSource {
            query: &self.query,
            inside: self.inside.as_deref(),
            contains: &self.contains,
            unless: &self.unless,
            allowed_per_function: self.allowed_per_function,
            include_tests,
        };
        if self.languages.is_empty() {
            return Err(io::Error::other(
                "name at least one of `languages` to search",
            ));
        }
        let pattern = Pattern::new(&source, &self.languages)?;
        let rewrite = self.rewrite.clone().map(|text| Rewrite {
            text,
            import: self.import.clone(),
        });
        match rewrite.as_ref().and_then(|r| r.problem(&pattern)) {
            Some(problem) => Err(io::Error::other(problem)),
            None => Ok(Finder::Query(Box::new(pattern), rewrite)),
        }
    }
}
