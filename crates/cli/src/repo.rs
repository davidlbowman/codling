use anyhow::{Context, Result, ensure};
use codling_core::{Language, Scan, Settings, scan_with, timeline};
use codling_pet::Story;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The directory a command works on, with its settings.
pub struct Repo {
    pub root: PathBuf,
    pub settings: Settings,
}

impl Repo {
    pub fn open(path: &Path) -> Result<Self> {
        let root = path
            .canonicalize()
            .with_context(|| format!("cannot open {}", path.display()))?;
        ensure!(root.is_dir(), "{} is not a directory", path.display());
        let settings = Settings::read(&root)?;
        Ok(Self { root, settings })
    }

    /// Measures the files on disk.
    pub fn scan(&self) -> Result<Scan> {
        Ok(scan_with(&self.root, &self.settings)?)
    }

    /// The codling's story, unless it is still an egg.
    pub fn story(&self) -> Result<Option<Story>> {
        if self.settings.since.is_none() {
            return Ok(None);
        }
        let steps = timeline(&self.root, &self.settings, 0)?;
        let language = main_language(&self.scan()?);
        Ok(Story::tell(&steps, self.settings.name.as_deref(), language))
    }
}

/// The language with the most lines.
fn main_language(scan: &Scan) -> Option<Language> {
    let mut lines: BTreeMap<Language, usize> = BTreeMap::new();
    for file in &scan.files {
        // TSX is TypeScript with markup in it.
        let language = match file.language {
            Language::Tsx => Language::TypeScript,
            other => other,
        };
        *lines.entry(language).or_default() += file.lines;
    }
    lines.remove(&Language::Other);
    let most = lines.into_iter().max_by_key(|(_, lines)| *lines);
    most.map(|(language, _)| language)
}
