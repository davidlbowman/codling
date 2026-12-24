use crate::trace::in_span;
use anyhow::{Context, Result, ensure};
use codling_core::{Assessment, Language, Scan, Settings, Step, scan_with, timeline};
use codling_pet::Story;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The directory a command works on, with its settings.
pub(crate) struct Repo {
    pub root: PathBuf,
    pub settings: Settings,
}

impl Repo {
    pub(crate) fn open(path: &Path) -> Result<Self> {
        let root = path
            .canonicalize()
            .with_context(|| format!("cannot open {}", path.display()))?;
        ensure!(root.is_dir(), "{} is not a directory", path.display());
        let settings = Settings::read(&root)?;
        Ok(Self { root, settings })
    }

    pub(crate) fn name(&self) -> String {
        let name = self.root.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }

    /// Measures the files on disk.
    pub(crate) fn scan(&self) -> Result<Scan> {
        Ok(in_span("scan", || scan_with(&self.root, &self.settings))?)
    }

    /// The codling's story, unless it is still an egg.
    pub(crate) fn story(&self) -> Result<Option<Story>> {
        self.tell_story(|_| None)
    }

    /// The story as it would go on if the files on disk became the next commit.
    pub(crate) fn story_if_landed(&self) -> Result<Option<Story>> {
        self.tell_story(|scan| {
            Some(Step {
                commit: String::new(),
                health: Assessment::new(scan, &self.settings.limits).health(),
            })
        })
    }

    fn tell_story(&self, next: impl FnOnce(&Scan) -> Option<Step>) -> Result<Option<Story>> {
        if self.settings.since.is_none() {
            return Ok(None);
        }
        let scan = self.scan()?;
        let mut steps = in_span("timeline", || timeline(&self.root, &self.settings, 0))?;
        steps.extend(next(&scan));
        let name = self.settings.name.as_deref();
        Ok(Story::tell(&steps, name, main_language(&scan)))
    }
}

/// The language with the most lines.
fn main_language(scan: &Scan) -> Option<Language> {
    let mut lines: BTreeMap<Language, usize> = BTreeMap::new();
    for file in &scan.files {
        if file.language.is_parsed() {
            *lines.entry(file.language.family()).or_default() += file.lines;
        }
    }
    let most = lines.into_iter().max_by_key(|(_, lines)| *lines);
    most.map(|(language, _)| language)
}
