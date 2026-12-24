//! Where the codling lives: its picture, how it feels, and who it is fighting.

use crate::{check, next, open, stdout, tenths};
use anyhow::{Context, Result, ensure};
use codling_core::{
    Assessment, Kind, Language, SETTINGS_FILE, Settings, by_package, power, run_git, scan_with,
    timeline, tracked_branch,
};
use codling_pet::{Form, Mood, Sprite, Story, creature, egg, foe, svg, tell, terminal};
use std::collections::BTreeMap;
use std::io::{IsTerminal, Write};
use std::path::Path;

/// Everything on the screen except the animation.
pub struct Home {
    story: Option<Story>,
    work: next::Output,
    changes: Option<check::Output>,
}

impl Home {
    pub fn read(root: &Path) -> Result<Self> {
        let settings = Settings::read(root)?;
        let ((work, changes), story) = rayon::join(
            || {
                rayon::join(
                    || next::find(root, None, 1, None),
                    || check::find(root, None).ok(),
                )
            },
            || story(root, &settings),
        );
        Ok(Self {
            story: story?,
            work: work?,
            changes,
        })
    }

    pub fn draw(&self, beat: usize, color: bool) -> Vec<String> {
        let mut lines = match &self.story {
            Some(story) => self.about(story, beat, color),
            None => beside(
                &egg(),
                color,
                &[
                    "An egg! It hatches when you run `codling init`.".into(),
                    String::new(),
                    format!("Power  {}", bar(self.work.power, color)),
                ],
            ),
        };
        lines.push(String::new());
        lines.extend(self.battle(color));
        lines
    }

    fn about(&self, story: &Story, beat: usize, color: bool) -> Vec<String> {
        let goal = if story.form == Form::Baby {
            format!(
                "Beaten {} of {} debt until it evolves",
                check::limits(story.beaten),
                check::limits(story.needed)
            )
        } else {
            format!("Beaten {} debt", check::limits(story.beaten))
        };
        let feeling = match story.mood {
            Mood::Happy => "happy",
            Mood::Fine => "fine",
            Mood::Tired => "tired",
            Mood::Corrupted => "corrupted. Fix some debt to bring it back",
        };
        beside(
            &creature(story, beat),
            color,
            &[
                format!("{} the {}", story.name, story.form.name()),
                format!("Feels {feeling}"),
                story.reason.clone(),
                String::new(),
                format!("Power  {}", bar(story.power, color)),
                format!("       {}", sparkline(&story.powers)),
                goal,
            ],
        )
    }

    /// The foe is the debt you are working on, or else what to fix next.
    fn battle(&self, color: bool) -> Vec<String> {
        let changes = self.changes.as_ref().map(|c| &c.comparison);
        let hit = changes.and_then(|c| {
            let landed = c.debt_after.total() < c.debt_before.total();
            c.better.first().filter(|_| landed)
        });
        let mut lines = if let Some(hit) = hit {
            let left = 1000 * hit.after / hit.before.max(1);
            let place = if hit.name.is_empty() {
                hit.path.clone()
            } else {
                format!("{}  {}", hit.path, hit.name)
            };
            let ending = if hit.after == 0 {
                "Defeated! Land it on the main branch to keep the win."
            } else {
                "Your changes landed a hit. Keep going!"
            };
            beside(
                &foe(hit.kind),
                color,
                &[
                    foe_name(hit.kind).into(),
                    place,
                    String::new(),
                    format!("HP     {}", bar(left, color)),
                    ending.into(),
                ],
            )
        } else if let Some(order) = self.work.work_orders.first() {
            let mut text = vec![
                format!("{} blocks the way!", foe_name(order.kind)),
                format!("{}:{}  {}", order.path, order.line, order.name),
            ];
            text.extend(order.why.iter().take(2).cloned());
            text.push(String::new());
            text.push(format!("HP     {}", bar(1000, color)));
            text.push("`codling next` has the battle plan".into());
            beside(&foe(order.kind), color, &text)
        } else {
            vec!["No foes left. Your codling is thriving.".into()]
        };
        if let Some(c) = changes.filter(|c| c.debt_after.total() > c.debt_before.total()) {
            lines.push(String::new());
            lines.push(format!(
                "Your changes would make it weaker: power {} -> {}. See `codling check`",
                tenths(c.power_before),
                tenths(c.power_after)
            ));
        }
        lines
    }
}

fn foe_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Tangled => "Snarlknot",
        Kind::Copied => "The Echo Twins",
        Kind::Circular => "Loopmaw",
        Kind::Unused => "Dustwraith",
    }
}

fn story(root: &Path, settings: &Settings) -> Result<Option<Story>> {
    if settings.since.is_none() {
        return Ok(None);
    }
    let steps = timeline(root, settings, 0)?;
    let language = main_language(root, settings)?;
    Ok(tell(&steps, settings.name.as_deref(), language))
}

/// The language with the most lines.
fn main_language(root: &Path, settings: &Settings) -> Result<Option<Language>> {
    let mut lines: BTreeMap<Language, usize> = BTreeMap::new();
    for file in scan_with(root, settings)?.files {
        // TSX is TypeScript with markup in it.
        let language = match file.language {
            Language::Tsx => Language::TypeScript,
            other => other,
        };
        *lines.entry(language).or_default() += file.lines;
    }
    lines.remove(&Language::Other);
    Ok(lines.into_iter().max_by_key(|(_, n)| *n).map(|(l, _)| l))
}

fn beside(sprite: &Sprite, color: bool, text: &[String]) -> Vec<String> {
    let picture = terminal(sprite, color);
    let above = picture.len().saturating_sub(text.len()) / 2;
    (0..picture.len().max(above + text.len()))
        .map(|i| {
            let blank = " ".repeat(18);
            let left = picture.get(i).unwrap_or(&blank);
            let right = i.checked_sub(above).and_then(|i| text.get(i));
            let line = format!("  {left}   {}", right.map_or("", String::as_str));
            line.trim_end().to_string()
        })
        .collect()
}

fn bar(value: u64, color: bool) -> String {
    let full = (value * 20 / 1000) as usize;
    let (on, off) = ("█".repeat(full), "░".repeat(20 - full));
    let tint = match value {
        0..350 => "38;2;240;110;120",
        350..600 => "38;2;250;200;100",
        _ => "38;2;122;214;182",
    };
    if color {
        format!("\x1b[{tint}m{on}{off}\x1b[0m {}", tenths(value))
    } else {
        format!("{on}{off} {}", tenths(value))
    }
}

/// The last steps, stretched so small changes are visible.
fn sparkline(powers: &[u64]) -> String {
    const LEVELS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let recent = &powers[powers.len().saturating_sub(20)..];
    let (min, max) = (recent.iter().min(), recent.iter().max());
    let (Some(min), Some(max)) = (min, max) else {
        return String::new();
    };
    let level = |p: &u64| (p - min) * 7 / (max - min).max(1);
    recent.iter().map(|p| LEVELS[level(p) as usize]).collect()
}

pub fn use_color() -> bool {
    std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty())
}

pub fn run() -> Result<()> {
    let root = open(Path::new("."))?;
    let home = Home::read(&root)?;
    let mut out = stdout();
    writeln!(out)?;
    for line in home.draw(0, use_color()) {
        writeln!(out, "{line}")?;
    }
    writeln!(out)?;
    out.flush()?;
    Ok(())
}

/// Writes `codling.toml`, so that the whole team shares one codling.
pub fn init(path: &Path, name: Option<String>, back: usize) -> Result<()> {
    let root = open(path)?;
    let mut settings = Settings::read(&root)?;
    ensure!(
        settings.since.is_none(),
        "it already hatched. Its story is in {SETTINGS_FILE}"
    );
    let branch = tracked_branch(&root, &settings);
    let max = format!("--max-count={}", back + 1);
    let list = run_git(&root, &["rev-list", "--first-parent", &max, &branch, "--"])
        .context("a codling needs a git repo with at least one commit")?;
    let since = list.lines().last().context("there are no commits yet")?;
    settings.since = Some(since.to_string());
    settings.name = name.or(settings.name);
    // Reading the story first means a failure leaves nothing behind.
    let story = story(&root, &settings)?.context("there are no commits yet")?;
    settings.name = Some(story.name.clone());
    settings.write(&root)?;

    let mut out = stdout();
    writeln!(out, "\nThe egg cracks open...\n")?;
    let text = [
        format!("It's {} the {}!", story.name, story.form.name()),
        format!("Power {}", tenths(story.power)),
        String::new(),
        format!("Commit {SETTINGS_FILE} so your team shares it."),
    ];
    for line in beside(&creature(&story, 0), use_color(), &text) {
        writeln!(out, "{line}")?;
    }
    writeln!(out)?;
    out.flush()?;
    Ok(())
}

pub fn badge(path: &Path) -> Result<()> {
    let root = open(path)?;
    let settings = Settings::read(&root)?;
    let story = story(&root, &settings)?.context("run `codling init` first")?;
    let title = format!("{} the {}", story.name, story.form.name());
    print!(
        "{}",
        svg(&creature(&story, 0), &title, story.power, &story.reason)
    );
    Ok(())
}

/// Every package has its own strength.
pub fn team(path: &Path, top: usize) -> Result<()> {
    let root = open(path)?;
    let settings = Settings::read(&root)?;
    let scan = scan_with(&root, &settings)?;
    let found = Assessment::new(&scan, &settings.limits);
    let mut packages: Vec<_> = by_package(&scan, &found)
        .into_iter()
        .filter(|(_, (lines, _))| *lines > 0)
        .map(|(path, (lines, debt))| (power(&debt, lines), debt, lines, path))
        .collect();
    packages.sort_by(|a, b| (a.0, b.1.total(), &a.3).cmp(&(b.0, a.1.total(), &b.3)));
    let mut out = stdout();
    writeln!(out, "{} packages, weakest first\n", packages.len())?;
    writeln!(out, "  power     debt    lines  package")?;
    for (power, debt, lines, path) in packages.iter().take(top) {
        writeln!(
            out,
            "  {:>5}  {:>7}  {lines:>7}  {path}",
            tenths(*power),
            check::limits(debt.total())
        )?;
    }
    if packages.len() > top {
        writeln!(out, "  and {} more", packages.len() - top)?;
    }
    out.flush()?;
    Ok(())
}
