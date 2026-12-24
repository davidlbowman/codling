//! Which standards a codebase has, and how far along each one is.

use crate::output::{Out, places, write_first};
use crate::repo::Repo;
use anyhow::Result;
use codling_core::{Place, SCHEMA_VERSION, Standard, Standards, Way};
use serde::Serialize;

#[derive(Serialize)]
pub struct StandardsReport {
    schema_version: u32,
    standards: Vec<Progress>,
    /// Every place that does a job in a way that some standard knows.
    places: Vec<Place>,
}

#[derive(Serialize)]
struct Progress {
    name: String,
    job: String,
    why: String,
    #[serde(rename = "use")]
    chosen: Option<String>,
    checked_by: Option<String>,
    ways: Vec<WayCount>,
}

#[derive(Serialize)]
struct WayCount {
    name: String,
    how: String,
    /// Missing if Codling cannot count it.
    places: Option<usize>,
    /// Codling can move it without an agent.
    movable: bool,
}

pub fn measure(repo: &Repo, standards: &Standards) -> Result<StandardsReport> {
    let places = standards.places(&repo.root, &repo.settings)?;
    let count = |standard: &Standard, way: &Way| WayCount {
        name: way.name.clone(),
        how: way.how.clone(),
        movable: way.is_movable(),
        places: way.is_counted().then(|| {
            let is_here = |p: &&Place| p.standard == standard.name && p.way == way.name;
            places.iter().filter(is_here).count()
        }),
    };
    let measure = |standard: &Standard| Progress {
        name: standard.name.clone(),
        job: standard.job.clone(),
        why: standard.why.clone(),
        chosen: standard.chosen.clone(),
        checked_by: standard.checked_by.clone(),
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

    /// Places that still use an old way.
    fn left(&self) -> usize {
        let old = self.ways.iter().filter(|w| !self.is_chosen(w));
        old.filter_map(|w| w.places).sum()
    }

    fn state(&self) -> String {
        if self.chosen.is_none() {
            return "not decided".into();
        }
        let is_counted = |w: &WayCount| !self.is_chosen(w) && w.places.is_some();
        match (self.left(), &self.checked_by) {
            (0, Some(tool)) if !self.ways.iter().any(is_counted) => format!("checked by {tool}"),
            (0, _) => "done".into(),
            (left, _) => format!("{} left", places(left)),
        }
    }
}

impl StandardsReport {
    /// How to choose, if something is not decided. It names every way, because the
    /// most common one can be the problem.
    pub fn how_to_decide(&self) -> Option<(&'static str, String)> {
        let standard = self.standards.iter().find(|s| s.chosen.is_none())?;
        let ways: Vec<&str> = standard.ways.iter().map(|w| w.name.as_str()).collect();
        let ways = ways.join(" or ");
        let step = format!("codling standard use {} WAY    ({ways})", standard.name);
        Some(("Decide", step))
    }

    /// The first standard with old code that can move without an agent.
    pub fn movable(&self) -> Option<&str> {
        let is_movable = |s: &&Progress| {
            let mut old = s.ways.iter().filter(|w| !s.is_chosen(w));
            s.chosen.is_some() && old.any(|w| w.movable && w.places > Some(0))
        };
        let standard = self.standards.iter().find(is_movable)?;
        Some(&standard.name)
    }

    /// How many old places a standard has.
    pub fn places_left(&self, name: &str) -> usize {
        let mut standards = self.standards.iter();
        standards.find(|s| s.name == name).map_or(0, Progress::left)
    }

    pub fn has_places_left(&self) -> bool {
        self.standards
            .iter()
            .any(|s| s.chosen.is_some() && s.left() > 0)
    }

    /// `top` is how many places to list for each standard.
    pub fn write(&self, out: Out, top: usize) -> Result<()> {
        let width = self.standards.iter().map(|s| s.name.len()).max();
        for standard in &self.standards {
            self.write_one(out, standard, width.unwrap_or(0), top)?;
        }
        Ok(())
    }

    fn write_one(&self, out: Out, standard: &Progress, width: usize, top: usize) -> Result<()> {
        let mark = match (&standard.chosen, standard.left()) {
            (None, _) => "?",
            (Some(_), 0) => "✓",
            (Some(_), _) => "✗",
        };
        let (name, state) = (&standard.name, standard.state());
        writeln!(out, "{mark} {name:<width$}  {}: {state}", standard.job)?;
        if mark == "✓" {
            return Ok(());
        }
        writeln!(out, "    {}", standard.why)?;
        for way in &standard.ways {
            let label = if standard.is_chosen(way) {
                "use"
            } else {
                "   "
            };
            let count = way.places.map_or("?".into(), |n| n.to_string());
            writeln!(out, "    {label} {count:>5}  {}: {}", way.name, way.how)?;
        }
        if standard.chosen.is_some() {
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
