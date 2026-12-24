//! Which standards a codebase has, and how far along each one is.

use crate::agent::places as find_places;
use crate::output::{Out, places, write_first};
use crate::repo::Repo;
use anyhow::Result;
use codling_core::{Place, SCHEMA_VERSION, Standard, Standards, Way};
use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct StandardsReport {
    schema_version: u32,
    standards: Vec<Progress>,
    /// Every place that does a job in a way that some standard knows.
    places: Vec<Place>,
}

#[derive(Serialize)]
struct Progress {
    name: String,
    intent: String,
    #[serde(rename = "use")]
    chosen: Option<String>,
    /// Nobody has decided yet.
    open: bool,
    check: Option<String>,
    ways: Vec<WayCount>,
}

#[derive(Serialize)]
struct WayCount {
    name: String,
    places: usize,
    /// Codling can move it without an agent.
    movable: bool,
}

/// Where a standard that comes with Codling is from.
pub(crate) fn from_library() -> String {
    format!("codling {}", env!("CARGO_PKG_VERSION"))
}

pub(crate) fn measure(repo: &Repo, standards: &Standards) -> Result<StandardsReport> {
    let places = find_places(repo, standards)?;
    let count = |standard: &Standard, way: &Way| {
        let is_here = |p: &&Place| p.standard == standard.name && p.way == way.name;
        WayCount {
            name: way.name.clone(),
            places: places.iter().filter(is_here).count(),
            movable: way.is_movable(),
        }
    };
    let measure = |standard: &Standard| Progress {
        name: standard.name.clone(),
        intent: standard.intent.clone(),
        chosen: standard.chosen.clone(),
        open: standard.is_open,
        check: standard.check.clone(),
        ways: standard.ways.iter().map(|w| count(standard, w)).collect(),
    };
    Ok(StandardsReport {
        schema_version: SCHEMA_VERSION,
        standards: standards.all.iter().map(measure).collect(),
        places,
    })
}

impl Progress {
    fn is_chosen(&self, way: &WayCount) -> bool {
        self.chosen.as_ref() == Some(&way.name)
    }

    /// Places that still use something that is banned.
    fn left(&self) -> usize {
        let old = self.ways.iter().filter(|w| !self.is_chosen(w));
        old.map(|w| w.places).sum()
    }

    fn state(&self) -> String {
        match (self.open, self.left(), &self.check) {
            (true, ..) => "not decided".into(),
            (_, 0, Some(check)) => format!("held by `{check}`"),
            (_, 0, None) => "done".into(),
            (_, left, _) => format!("{} left", places(left)),
        }
    }
}

impl StandardsReport {
    /// How to choose, if something is not decided. It names every way, because the
    /// most common one can be the problem.
    pub(crate) fn how_to_decide(&self) -> Option<(&'static str, String)> {
        let standard = self.standards.iter().find(|s| s.open)?;
        let ways: Vec<&str> = standard.ways.iter().map(|w| w.name.as_str()).collect();
        let ways = ways.join(" or ");
        let step = format!("codling standard use {} WAY    ({ways})", standard.name);
        Some(("Decide", step))
    }

    /// The first standard with old code that can move without an agent.
    pub(crate) fn movable(&self) -> Option<&str> {
        let is_movable = |s: &&Progress| {
            let mut old = s.ways.iter().filter(|w| !s.is_chosen(w));
            !s.open && old.any(|w| w.movable && w.places > 0)
        };
        let standard = self.standards.iter().find(is_movable)?;
        Some(&standard.name)
    }

    /// How many old places a standard has.
    pub(crate) fn places_left(&self, name: &str) -> usize {
        let mut standards = self.standards.iter();
        standards.find(|s| s.name == name).map_or(0, Progress::left)
    }

    pub(crate) fn has_places_left(&self) -> bool {
        self.standards.iter().any(|s| !s.open && s.left() > 0)
    }

    /// `top` is how many places to list for each standard.
    pub(crate) fn write(&self, out: Out, top: usize) -> Result<()> {
        let width = self.standards.iter().map(|s| s.name.len()).max();
        for standard in &self.standards {
            self.write_one(out, standard, width.unwrap_or(0), top)?;
        }
        Ok(())
    }

    fn write_one(&self, out: Out, standard: &Progress, width: usize, top: usize) -> Result<()> {
        let mark = match (standard.open, standard.left()) {
            (true, _) => "?",
            (false, 0) => "✓",
            (false, _) => "✗",
        };
        let (name, state) = (&standard.name, standard.state());
        writeln!(out, "{mark} {name:<width$}  {state}")?;
        writeln!(out, "    {}", standard.intent)?;
        if mark == "✓" {
            return Ok(());
        }
        for way in &standard.ways {
            let label = match (standard.open, standard.is_chosen(way)) {
                (true, _) => "   ",
                (false, true) => "use",
                (false, false) => "ban",
            };
            writeln!(out, "    {label} {:>5}  {}", way.places, way.name)?;
        }
        if !standard.open {
            let is_old = |p: &&Place| {
                p.standard == standard.name && standard.chosen.as_ref() != Some(&p.way)
            };
            let old: Vec<&Place> = self.places.iter().filter(is_old).collect();
            let lines = old.iter().map(|p| format!("    {}:{}", p.path, p.line));
            write_first(out, top, lines)?;
        }
        writeln!(out)?;
        Ok(())
    }
}
