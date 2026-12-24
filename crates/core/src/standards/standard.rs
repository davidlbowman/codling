//! One standard: a job, the ways to do it, and the one that was chosen.

use super::pattern::{Pattern, PatternSource};
use super::rewrite::Rewrite;
use crate::Language;
use crate::languages::first_line;
use crate::settings::PathPatterns;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::io;
use tree_sitter::Node;

/// A standard as people write it, in a file of its own.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StandardSource {
    job: String,
    #[serde(rename = "use")]
    chosen: Option<String>,
    why: String,
    from: Option<String>,
    checked_by: Option<String>,
    #[serde(default)]
    languages: Vec<Language>,
    #[serde(default)]
    files: Vec<String>,
    #[serde(default)]
    include_tests: bool,
    ways: BTreeMap<String, WaySource>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WaySource {
    how: String,
    query: Option<String>,
    inside: Option<String>,
    #[serde(default)]
    allowed_per_function: usize,
    #[serde(default)]
    except: Vec<String>,
    rewrite: Option<String>,
    import: Option<String>,
}

#[derive(Debug)]
pub struct Standard {
    /// The name of its file.
    pub name: String,
    /// What the ways are for, such as "Calling other services".
    pub job: String,
    /// The way to do it. Missing while nobody has decided.
    pub chosen: Option<String>,
    pub why: String,
    /// Where it was copied from.
    pub from: Option<String>,
    /// Another tool that fails when someone goes against it.
    pub checked_by: Option<String>,
    pub ways: Vec<Way>,
    /// Only these paths, written as in `.gitignore`. All of them if missing.
    files: Option<PathPatterns>,
    /// Tests, demos and benchmarks are left out unless this is set.
    include_tests: bool,
}

/// One way to do the job.
#[derive(Debug)]
pub struct Way {
    pub name: String,
    /// What to do, in words an agent can follow.
    pub how: String,
    /// Missing if Codling cannot find it by itself.
    pub(super) pattern: Option<Pattern>,
    /// Turns this way into the chosen one, without an agent.
    pub(super) rewrite: Option<Rewrite>,
}

impl Way {
    /// Can Codling count where it is used?
    pub fn is_counted(&self) -> bool {
        self.pattern.is_some()
    }

    /// Can Codling move it by itself?
    pub fn is_movable(&self) -> bool {
        self.rewrite.is_some()
    }
}

impl Standard {
    pub fn parse(name: &str, text: &str) -> io::Result<Self> {
        let fail = |message: String| io::Error::other(format!("standard {name}: {message}"));
        let source: StandardSource = toml::from_str(text).map_err(|e| fail(e.to_string()))?;
        let languages = &source.languages;
        let include_tests = source.include_tests;
        let mut ways = Vec::new();
        for (way, source) in source.ways {
            let pattern = source.query.as_deref().map(|query| PatternSource {
                query,
                inside: source.inside.as_deref(),
                allowed_per_function: source.allowed_per_function,
                except: &source.except,
                include_tests,
            });
            if pattern.is_some() && languages.is_empty() {
                return Err(fail("name at least one of `languages` to search".into()));
            }
            let pattern = pattern.map(|p| Pattern::new(&p, languages)).transpose();
            let pattern = pattern.map_err(|e| fail(format!("way {way}: {e}")))?;
            let rewrite = source.rewrite.map(|text| Rewrite {
                text,
                import: source.import,
            });
            if let Some(problem) = rewrite.as_ref().and_then(|r| r.problem(pattern.as_ref())) {
                return Err(fail(format!("way {way}: {problem}")));
            }
            ways.push(Way {
                pattern,
                rewrite,
                name: way,
                how: source.how,
            });
        }
        let standard = Self {
            name: name.to_string(),
            job: source.job,
            chosen: source.chosen,
            why: source.why,
            from: source.from,
            checked_by: source.checked_by,
            ways,
            files: match source.files.as_slice() {
                [] => None,
                lines => Some(PathPatterns::new(lines)?),
            },
            include_tests: source.include_tests,
        };
        standard.problem().map_or(Ok(()), |p| Err(fail(p)))?;
        Ok(standard)
    }

    /// A standard that nothing can hold is only a wish.
    fn problem(&self) -> Option<String> {
        let names: Vec<&str> = self.ways.iter().map(|w| w.name.as_str()).collect();
        if let Some(chosen) = self.chosen.as_deref().filter(|c| !names.contains(c)) {
            let names = names.join(", ");
            return Some(format!("`use` is {chosen}, but the ways are {names}"));
        }
        let is_held = self.checked_by.is_some()
            || self
                .ways
                .iter()
                .any(|w| w.is_counted() && self.chosen.as_ref() != Some(&w.name));
        (!is_held).then(|| {
            "nothing checks it. Give a way that should go away a `query`, or name a tool in \
             `checked_by`"
                .into()
        })
    }

    /// The way that was chosen.
    pub fn choice(&self) -> Option<&Way> {
        let chosen = self.chosen.as_ref()?;
        self.ways.iter().find(|w| w.name == *chosen)
    }

    /// Ways that should go away, now that another one was chosen.
    pub fn old_ways(&self) -> impl Iterator<Item = &Way> {
        let chosen = self.chosen.as_ref();
        let ways = self.ways.iter().filter(move |_| chosen.is_some());
        ways.filter(move |w| Some(&w.name) != chosen)
    }

    pub(super) fn applies_to(&self, path: &str, is_test: bool) -> bool {
        (self.include_tests || !is_test) && self.files.as_ref().is_none_or(|f| f.matches(path))
    }

    /// The name of a way and a line, for each place that does this job.
    pub(super) fn find(
        &self,
        path: &str,
        root: Node,
        language: Language,
        source: &[u8],
    ) -> Vec<(&str, usize)> {
        let ways = self.ways.iter();
        ways.filter_map(|way| Some((way, way.pattern.as_ref()?)))
            .flat_map(|(way, pattern)| {
                let found = pattern.find(path, root, language, source);
                found
                    .into_iter()
                    .map(|m| (way.name.as_str(), first_line(m.node)))
            })
            .collect()
    }
}
