//! Finds out what each name in the code really refers to, through imports,
//! renames and re-exports.
//!
//! It never guesses. When only a glob import from outside the codebase could
//! explain a name, that name counts in some languages, and in others
//! nothing does that is not certain.

use super::search_path::SearchPath;
use crate::Language;
use crate::languages::{Exports, Form, Layout, Name, NameRules, Outline, Scope};
use crate::paths::stem;
use rustc_hash::FxHashMap;
use rustc_hash::FxHashSet;
use std::collections::{BTreeMap, BTreeSet};

/// Imports of imports, before giving up on code that cannot compile.
const DEEPEST: usize = 24;

pub(super) type Path = Vec<String>;
/// Modules and names that were already looked at.
type Seen = FxHashSet<(Path, String)>;

/// A file that names things.
pub(super) struct NamedFile {
    pub path: String,
    pub rules: &'static NameRules,
    pub outline: Outline,
}

/// What every language of the codebase calls things. They cannot name each other.
pub(super) struct Indexes(Vec<Index>);

/// What every module of the codebase has in it, for one language.
pub(super) struct Index {
    rules: &'static NameRules,
    modules: Modules,
    /// Names of packages, by directory.
    packages: BTreeMap<String, String>,
    search_path: SearchPath,
}

pub(super) type Modules = FxHashMap<Path, Module>;

#[derive(Default)]
pub(super) struct Module {
    /// Is it a file, or only a directory that has some?
    pub is_file: bool,
    /// No import starts in it, because it is part of a longer name.
    pub is_package: bool,
    /// Modules that are files or directories in this one.
    pub files: BTreeSet<String>,
    exports: Exports,
    items: FxHashSet<String>,
    /// Paths in full, by name.
    imports: FxHashMap<String, Path>,
    globs: Vec<Path>,
}

/// What a name can refer to.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Meaning {
    path: Path,
    /// A rule with fewer parts than this says nothing about it, because it came
    /// from a glob import and nobody knows if it is there.
    at_least: usize,
}

/// How a name gets its meaning.
enum Explained {
    Certain(Vec<Meaning>),
    /// Nothing says what it is, but these imports of everything could.
    ByGlobs(Vec<Path>),
}

/// Something a rule bans, such as `std::time::Instant`.
#[derive(Clone, Debug)]
pub(super) struct Target {
    /// What stands between its parts, which says what language it is about.
    separator: &'static str,
    parts: Path,
    /// `a::*` is everything directly in `a`, but `a::b` can always use itself.
    is_everything_in: bool,
    /// `a::b!` is only the macro, because a module can have the same name. Any
    /// form if this is plain.
    form: Form,
}

/// A name that is about a target.
pub(super) struct Use<'f> {
    pub name: &'f Name,
    /// How many more parts it has than the target.
    pub beyond: usize,
}

/// A name in a file whose place in the codebase is known.
struct Position<'a> {
    file: &'a NamedFile,
    /// Its package and the modules it is in.
    module: Path,
}

/// A file, and everything that each name in it can mean.
pub(super) struct LookedUp<'a> {
    index: &'a Index,
    position: Position<'a>,
    /// Each with where its meanings are, because most are written many times.
    names: Vec<(&'a Name, usize)>,
    meanings: Vec<Vec<Meaning>>,
}

impl Target {
    /// None unless some language writes names like this and can follow them.
    pub(super) fn parse(text: &str) -> Option<Self> {
        let mut all = Language::all_rules().filter_map(|r| r.names.as_ref());
        let (rules, form, mut parts) = all.find_map(|rules| {
            let (mark, form) = rules.form_mark;
            let (text, form) = match text.strip_suffix(mark) {
                Some(text) => (text, form),
                None => (text, Form::Plain),
            };
            let parts = match text.contains(rules.separator) {
                true => text.split(rules.separator).map(str::to_string).collect(),
                false => (rules.full_word)(text)?,
            };
            Some((rules, form, parts))
        })?;
        let is_everything_in = parts.last().is_some_and(|p| p == "*");
        if is_everything_in {
            parts.pop();
        }
        let is_name = |part: &String| {
            let is_letter = |c: char| c.is_alphanumeric() || c == '_';
            !part.is_empty() && part.chars().all(is_letter)
        };
        parts.iter().all(is_name).then_some(Self {
            separator: rules.separator,
            parts,
            is_everything_in,
            form,
        })
    }

    /// Is this how the language writes names?
    pub(super) fn is_for(&self, rules: &NameRules) -> bool {
        self.separator == rules.separator
    }

    pub(super) fn rules(&self) -> Option<&'static NameRules> {
        let mut all = Language::all_rules().filter_map(|r| r.names.as_ref());
        all.find(|rules| self.is_for(rules))
    }

    pub(super) fn last(&self) -> &str {
        self.parts.last().map_or("", String::as_str)
    }

    pub(super) fn text(&self) -> String {
        self.parts.join(self.separator)
    }

    /// What to import so that this can be written in so many parts, and the parts
    /// that come after that. All of it if this has fewer.
    pub(super) fn split_for(&self, written: usize) -> (Self, &[String]) {
        let after = written.saturating_sub(1);
        let end = self.parts.len().checked_sub(after).filter(|end| *end > 1);
        let (import, after) = self.parts.split_at(end.unwrap_or(self.parts.len()));
        let import = Self {
            parts: import.to_vec(),
            ..*self
        };
        (import, after)
    }
}

impl<'f> LookedUp<'f> {
    /// Names that a target is about. Imports count too, because that is where a
    /// file starts to depend on something.
    pub(super) fn find(&self, target: &Target) -> Vec<Use<'f>> {
        if !target.is_for(self.index.rules) {
            return Vec::new();
        }
        let meant = self.index.meanings_of_target(&self.position, target);
        let is_banned = |name: &Name, meaning: &Meaning, banned: &Path| {
            let is_everything_in = target.is_everything_in;
            self.index
                .is_banned(&self.position, name, meaning, banned, is_everything_in)
        };
        let find = |(name, meanings): &(&'f Name, usize)| {
            let mut pairs = self.meanings[*meanings]
                .iter()
                .flat_map(|m| meant.iter().map(move |t| (m, t)));
            let (meaning, banned) = pairs.find(|(m, banned)| is_banned(name, m, banned))?;
            let beyond = meaning.path.len() - banned.len();
            let has_form = match target.form {
                Form::Plain => true,
                Form::Macro => beyond == 0 && (name.form == Form::Macro || name.import.is_some()),
                Form::Call => {
                    beyond == usize::from(target.is_everything_in) && name.form == Form::Call
                }
            };
            has_form.then_some(Use { name, beyond })
        };
        self.names.iter().filter_map(find).collect()
    }
}

impl Indexes {
    /// `packages` has the directory and manifest of each.
    pub(super) fn new(files: &[NamedFile], packages: &BTreeMap<String, String>) -> Self {
        let mut all: BTreeMap<&str, Vec<&NamedFile>> = BTreeMap::new();
        for file in files {
            all.entry(file.rules.separator).or_default().push(file);
        }
        let index = |files: &Vec<&NamedFile>| Index::new(files[0].rules, files, packages);
        Self(all.values().map(index).collect())
    }

    /// The one that knows a file.
    pub(super) fn of(&self, file: &NamedFile) -> Option<&Index> {
        let mut all = self.0.iter();
        all.find(|index| index.rules.separator == file.rules.separator)
    }
}

impl Index {
    fn new(
        rules: &'static NameRules,
        files: &[&NamedFile],
        packages: &BTreeMap<String, String>,
    ) -> Self {
        let mut index = Self {
            rules,
            modules: Modules::default(),
            packages: BTreeMap::new(),
            search_path: SearchPath::default(),
        };
        if let Layout::Packages { name, .. } = rules.layout {
            let name = |(at, text): (&String, &String)| Some((at.clone(), name(text)?));
            index.packages = packages.iter().filter_map(name).collect();
        }
        // Items first, because imports are read relative to them.
        for file in files {
            index.add_items(file);
        }
        if let Layout::Directories { .. } = rules.layout {
            index.search_path = SearchPath::new(&index.modules);
        }
        for file in files {
            index.add_imports(file);
        }
        index
    }

    fn add_items(&mut self, file: &NamedFile) {
        let base = self.module_of(file);
        if let Layout::Directories { own_file } = self.rules.layout {
            for at in 1..base.len() {
                let around = self.modules.entry(base[..at].to_vec()).or_default();
                around.files.insert(base[at].clone());
            }
            let module = self.modules.entry(base.clone()).or_default();
            module.is_file = true;
            module.is_package |= stem(&file.path) == own_file;
            module.exports = file.outline.exports.clone();
        }
        for scope in &file.outline.scopes {
            let Some(module) = &scope.module else {
                continue;
            };
            let path = [base.as_slice(), module.as_slice()].concat();
            let entry = self.modules.entry(path).or_default();
            entry.items.extend(scope.items.iter().cloned());
        }
    }

    fn add_imports(&mut self, file: &NamedFile) {
        let base = self.module_of(file);
        for scope in file.outline.scopes.iter().filter(|s| s.module.is_some()) {
            let mut path = base.clone();
            path.extend(scope.module.iter().flatten().cloned());
            let read = |import: &Path| self.imported(file, &path, scope, import);
            let imports = scope.imports.iter().map(|(n, p)| (n.clone(), read(p)));
            let imports: Vec<_> = imports.collect();
            let globs: Vec<Path> = scope.globs.iter().map(read).collect();
            let entry = self.modules.entry(path).or_default();
            entry.imports.extend(imports);
            entry.globs.extend(globs);
        }
    }

    /// The package of a file, and the module it is.
    fn module_of(&self, file: &NamedFile) -> Path {
        let module = match self.rules.layout {
            Layout::Packages { module, .. } => module,
            Layout::Directories { own_file } => return SearchPath::module(&file.path, own_file),
        };
        let is_around = |directory: &&String| {
            let rest = file.path.strip_prefix(directory.as_str());
            directory.is_empty() || rest.is_some_and(|r| r.starts_with('/'))
        };
        let directory = self
            .packages
            .keys()
            .filter(is_around)
            .max_by_key(|d| d.len());
        let directory = directory.map_or("", String::as_str);
        let name = self.packages.get(directory);
        let inside = file.path[directory.len()..].trim_start_matches('/');
        let mut path = vec![name.map_or("crate", String::as_str).to_string()];
        path.extend(module(inside));
        path
    }

    /// Finds out what every name in a file means, which takes far longer than
    /// comparing that with a target.
    pub(super) fn look_up<'f>(&'f self, file: &'f NamedFile) -> LookedUp<'f> {
        let position = Position {
            module: self.module_of(file),
            file,
        };
        // Everything that `meanings` goes by.
        let same = |n: &'f Name| (n.scope, &n.path, n.form == Form::Macro, n.import.is_some());
        let mut known = FxHashMap::default();
        let mut meanings = Vec::new();
        let mut look_up = |name: &'f Name| {
            let at = *known.entry(same(name)).or_insert_with(|| {
                meanings.push(self.meanings(&position, name));
                meanings.len() - 1
            });
            (name, at)
        };
        LookedUp {
            names: file.outline.names.iter().map(&mut look_up).collect(),
            meanings,
            index: self,
            position,
        }
    }

    /// Every path that leads to the target.
    fn meanings_of_target(&self, position: &Position, target: &Target) -> Vec<Path> {
        let mut path = match self.rules.layout {
            Layout::Packages { .. } => target.parts.clone(),
            Layout::Directories { .. } => self.located(&position.module, &target.parts),
        };
        if path[0] == "crate" {
            path[0].clone_from(&position.module[0]);
        }
        (self.rules.same_as)(&mut path);
        let start = Meaning { path, at_least: 0 };
        let all = self.follow(start);
        all.into_iter().map(|m| m.path).collect()
    }

    fn is_banned(
        &self,
        position: &Position,
        name: &Name,
        meaning: &Meaning,
        banned: &[String],
        is_everything_in: bool,
    ) -> bool {
        let path = &meaning.path;
        if !path.starts_with(banned) {
            return false;
        }
        if !is_everything_in {
            return banned.len() >= meaning.at_least;
        }
        // It may come from a module that nobody here can look into. That module's
        // import counts, and what might be from it does not.
        if meaning.at_least > banned.len() {
            return false;
        }
        let end = self.end_of(&banned.to_vec(), &mut Seen::default());
        let is_known = self.modules.contains_key(&end);
        let Some(part) = path.get(banned.len()) else {
            return name.is_glob && !is_known;
        };
        // Modules in this file count as part of where the name is.
        let mut own = position.module.clone();
        own.extend_from_slice(module_in_file(&position.file.outline, name.scope));
        let is_itself = own.starts_with(banned) && own.get(banned.len()) == Some(part);
        // Nobody knows what is in a module from elsewhere, so that counts.
        let is_there = !is_known
            || match self.exists(&end, part, false, &mut Seen::default()) {
                Some(is_there) => is_there,
                None => self.rules.counts_doubt,
            };
        !is_itself && is_there
    }

    fn meanings(&self, position: &Position, name: &Name) -> Vec<Meaning> {
        let starts = self.absolute(position, name);
        let mut all: Vec<Meaning> = Vec::new();
        for start in starts {
            for meaning in self.follow(start) {
                if !all.contains(&meaning) {
                    all.push(meaning);
                }
            }
        }
        all
    }

    /// Full paths that a name can stand for where it is written.
    fn absolute(&self, position: &Position, name: &Name) -> Vec<Meaning> {
        let file = position.file;
        let scopes = &file.outline.scopes;
        let mut module = position.module.clone();
        module.extend_from_slice(module_in_file(&file.outline, name.scope));
        let certain = |path: Path| Meaning { path, at_least: 0 };
        if name.import.is_some() {
            let scope = &scopes[name.scope];
            return vec![certain(self.imported(file, &module, scope, &name.path))];
        }
        if let Some(path) = (self.rules.relative)(&file.path, &module, &name.path) {
            return vec![certain(path)];
        }
        match self.explain(position, name, module) {
            Explained::Certain(all) => all,
            Explained::ByGlobs(globs) => self.through_globs(name, globs),
        }
    }

    /// Looks for what gives a name its meaning, from the inside out.
    fn explain(&self, position: &Position, name: &Name, module: Path) -> Explained {
        let file = position.file;
        let scopes = &file.outline.scopes;
        let (first, rest) = (&name.path[0], &name.path[1..]);
        let certain = |mut path: Path| {
            path.extend_from_slice(rest);
            (self.rules.same_as)(&mut path);
            Explained::Certain(vec![Meaning { path, at_least: 0 }])
        };
        let mut globs = Vec::new();
        let mut at = Some(name.scope);
        while let Some(scope) = at.map(|i| &scopes[i]) {
            let read = |path: &Path| self.imported(file, &module, scope, path);
            // A module can be in more than one file, so ask what all of them say.
            let whole = scope
                .module
                .as_ref()
                .and_then(|_| self.modules.get(&module));
            let import = match whole {
                Some(whole) => whole.import(first).cloned(),
                None => scope.imports.get(first).map(read),
            };
            if let Some(path) = import {
                return certain(path);
            }
            if scope.items.contains(first) {
                // Nobody outside can name what is defined in a block.
                return match scope.module {
                    Some(_) => certain([module, vec![first.clone()]].concat()),
                    None => Explained::Certain(Vec::new()),
                };
            }
            match whole {
                Some(whole) => globs.extend(whole.globs.iter().cloned()),
                None => globs.extend(scope.globs.iter().map(read)),
            }
            // Modules do not see what is in the module around them.
            at = scope.parent.filter(|_| scope.module.is_none());
        }
        Explained::ByGlobs(globs)
    }

    /// What a name can mean when nothing but a glob import explains it.
    fn through_globs(&self, name: &Name, globs: Vec<Path>) -> Vec<Meaning> {
        let mut all: Vec<Meaning> = Vec::new();
        for mut glob in globs {
            let known = self.exists(&glob, &name.path[0], true, &mut Seen::default());
            if known != Some(false) {
                let at_least = if known.is_none() { glob.len() + 1 } else { 0 };
                glob.extend_from_slice(&name.path);
                all.push(Meaning {
                    path: glob,
                    at_least,
                });
            }
        }
        if !self.is_certain_enough(&all) {
            return Vec::new();
        }
        if all.iter().all(|m| m.at_least > 0) {
            let path = (self.rules.unexplained)(&name.path, name.form);
            all.extend(path.map(|mut path| {
                (self.rules.same_as)(&mut path);
                Meaning { path, at_least: 0 }
            }));
        }
        all
    }

    /// Several imports of everything can have a name, and only the last one counts.
    fn is_certain_enough(&self, by_globs: &[Meaning]) -> bool {
        self.rules.counts_doubt || by_globs.len() < 2 && by_globs.iter().all(|m| m.at_least == 0)
    }

    /// Where a path from one of the directories that get searched leads.
    fn located(&self, module: &[String], path: &[String]) -> Path {
        self.search_path.find(&self.modules, module, path)
    }

    /// The full path of an import. It can start with something next to it, or
    /// with a package.
    fn imported(&self, file: &NamedFile, module: &Path, scope: &Scope, import: &Path) -> Path {
        if let Some(path) = (self.rules.relative)(&file.path, module, import) {
            return path;
        }
        if let Layout::Directories { .. } = self.rules.layout {
            let mut path = self.located(module, import);
            (self.rules.same_as)(&mut path);
            return path;
        }
        let mut path = import.clone();
        let first = &import[0];
        let is_item = scope.items.contains(first)
            || self
                .modules
                .get(module)
                .is_some_and(|m| m.items.contains(first));
        if is_item {
            path.clone_from(module);
            path.extend(import.iter().cloned());
        } else if let Some((around, other)) = renamed(file, scope, import) {
            path = self.imported(file, module, around, other);
            path.extend(import[1..].iter().cloned());
        }
        (self.rules.same_as)(&mut path);
        path
    }

    /// Is there something with this name in a module, or for `by_glob`, does
    /// importing everything from it give that? None if only code from elsewhere
    /// could say.
    fn exists(&self, module: &Path, name: &str, by_glob: bool, seen: &mut Seen) -> Option<bool> {
        if !seen.insert((module.clone(), name.to_string())) {
            // Modules that import everything from each other add nothing new.
            return Some(false);
        }
        let Some(found) = self.modules.get(&self.end_of(module, seen)) else {
            let is_ours = self.modules.contains_key(&module[..1]);
            return is_ours.then_some(false);
        };
        if by_glob && let Some(answer) = found.exports_say(name) {
            return answer;
        }
        if found.has(name) {
            return Some(true);
        }
        if found.files.contains(name) {
            // Importing everything only has it if something imported it before.
            return (!by_glob).then_some(true);
        }
        let mut answer = Some(false);
        for glob in &found.globs {
            match self.exists(glob, name, true, seen) {
                Some(true) => return Some(true),
                Some(false) => {}
                None => answer = None,
            }
        }
        answer
    }

    /// Where a path ends up after following every import.
    fn end_of(&self, path: &Path, seen: &mut Seen) -> Path {
        let mut path = path.clone();
        for _ in 0..DEEPEST {
            match self.step(&path, seen).into_iter().next() {
                Some(next) if next.path != path => path = next.path,
                _ => break,
            }
        }
        path
    }

    /// The path itself, and every path that it leads to.
    fn follow(&self, start: Meaning) -> Vec<Meaning> {
        let mut all = vec![start];
        let mut at = 0;
        while at < all.len() && at < DEEPEST {
            let from = all[at].clone();
            for mut next in self.step(&from.path, &mut Seen::default()) {
                (self.rules.same_as)(&mut next.path);
                if from.at_least > 0 {
                    next.at_least = next.at_least.max(next.path.len());
                }
                if all.iter().all(|known| known.path != next.path) {
                    all.push(next);
                }
            }
            at += 1;
        }
        all
    }

    /// Follows the first import on the way of a path.
    fn step(&self, path: &Path, seen: &mut Seen) -> Vec<Meaning> {
        for at in 1..path.len() {
            let Some(module) = self.modules.get(&path[..at]) else {
                return Vec::new();
            };
            let name = &path[at];
            // `a.b.c` goes through the file `a/b`, also when `a` has another `b`.
            if at + 1 < path.len() && module.files.contains(name) {
                continue;
            }
            if let Some(import) = module.import(name) {
                let mut new = import.clone();
                new.extend_from_slice(&path[at + 1..]);
                return vec![Meaning {
                    path: new,
                    at_least: 0,
                }];
            }
            if module.items.contains(name) || module.files.contains(name) {
                continue;
            }
            let through = |glob: &Path| {
                let known = self.exists(glob, name, true, seen);
                (known != Some(false)).then(|| {
                    let mut new = glob.clone();
                    new.extend_from_slice(&path[at..]);
                    let at_least = if known.is_none() { glob.len() + 1 } else { 0 };
                    Meaning {
                        path: new,
                        at_least,
                    }
                })
            };
            let all: Vec<Meaning> = module.globs.iter().filter_map(through).collect();
            return if self.is_certain_enough(&all) {
                all
            } else {
                Vec::new()
            };
        }
        Vec::new()
    }

    /// Can code at this name use `target` by its last part, and does anything
    /// have that name already?
    pub(super) fn binding(&self, file: &NamedFile, name: &Name, target: &Target) -> Binding {
        let scopes = &file.outline.scopes;
        let last = target.last();
        let mut full = target.parts.clone();
        let module = self.module_of(file);
        if full[0] == "crate" {
            full[0].clone_from(&module[0]);
        }
        let is_at_home = full[..full.len() - 1] == module[..];
        let is_top = module_in_file(&file.outline, name.scope).is_empty();
        let is_import = |s: &Scope| s.imports.get(last).is_some_and(|p| *p == target.parts);
        let is_other = |s: &Scope| {
            s.items.contains(last) || s.imports.get(last).is_some_and(|p| *p != target.parts)
        };
        if is_top && is_at_home {
            Binding::Known
        } else if !is_top || scopes.iter().any(is_other) {
            Binding::Taken
        } else if is_import(&scopes[0]) {
            Binding::Known
        } else {
            Binding::Free
        }
    }
}

pub(super) enum Binding {
    /// The short name works as it is.
    Known,
    /// The short name works after importing it.
    Free,
    /// The short name is something else.
    Taken,
}

impl Module {
    fn import(&self, name: &str) -> Option<&Path> {
        self.imports.get(name)
    }

    fn has(&self, name: &str) -> bool {
        self.items.contains(name) || self.import(name).is_some()
    }

    /// What the module itself says about importing everything from it, if it does.
    /// None within that if nobody can know.
    fn exports_say(&self, name: &str) -> Option<Option<bool>> {
        match &self.exports {
            Exports::Everything => None,
            Exports::Only(names) if names.contains(name) => None,
            Exports::Only(_) => Some(Some(false)),
            Exports::Unknown => Some(None),
        }
    }
}

/// Another import that the first part of this one is about, and where that is.
fn renamed<'f>(
    file: &'f NamedFile,
    scope: &'f Scope,
    import: &Path,
) -> Option<(&'f Scope, &'f Path)> {
    let first = &import[0];
    let scopes = &file.outline.scopes;
    let outer = |s: &&'f Scope| {
        let parent = s.parent.filter(|_| s.module.is_none());
        parent.map(|i| &scopes[i])
    };
    let mut around = std::iter::successors(Some(scope), outer);
    around.find_map(|scope| {
        let other = scope.imports.get(first)?;
        // `use a::a` is about a package, not about itself.
        (other[0] != *first).then_some((scope, other))
    })
}

/// The modules around a scope, within its file.
fn module_in_file(outline: &Outline, scope: usize) -> &[String] {
    let scopes = &outline.scopes;
    let mut around = std::iter::successors(Some(&scopes[scope]), |s| Some(&scopes[s.parent?]));
    around.find_map(|s| s.module.as_deref()).unwrap_or_default()
}
