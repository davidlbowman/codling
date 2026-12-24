//! Finds out what each name in the code really refers to, through imports,
//! renames and re-exports.
//!
//! It never guesses that a name is fine. When only a glob import from outside the
//! codebase could explain a name, that name counts.

use crate::languages::{Name, NameRules, Outline, Scope};
use rustc_hash::FxHashMap;
use rustc_hash::FxHashSet;
use std::collections::BTreeMap;

/// Imports of imports, before giving up on code that cannot compile.
const DEEPEST: usize = 24;

type Path = Vec<String>;
/// Modules and names that were already looked at.
type Seen = FxHashSet<(Path, String)>;

/// A file that names things.
pub(super) struct NamedFile {
    pub path: String,
    pub rules: &'static NameRules,
    pub outline: Outline,
}

/// What every module of the codebase has in it.
#[derive(Default)]
pub(super) struct Index {
    modules: FxHashMap<Path, Module>,
    /// Names of packages, by directory.
    packages: BTreeMap<String, String>,
}

#[derive(Default)]
struct Module {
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
    parts: Path,
    /// `a::*` is everything directly in `a`, but `a::b` can always use itself.
    is_everything_in: bool,
    /// `a::b!` is only the macro, because a module can have the same name.
    is_macro: bool,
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
        let rules = crate::Language::all_rules().filter_map(|r| r.names.as_ref());
        let mut separators = rules.map(|r| r.separator);
        let separator = separators.find(|s| text.contains(s))?;
        let without_mark = text.strip_suffix('!');
        let mut parts: Path = without_mark
            .unwrap_or(text)
            .split(separator)
            .map(str::to_string)
            .collect();
        let is_everything_in = parts.last().is_some_and(|p| p == "*");
        if is_everything_in {
            parts.pop();
        }
        let is_name = |part: &String| {
            let is_letter = |c: char| c.is_alphanumeric() || c == '_';
            !part.is_empty() && part.chars().all(is_letter)
        };
        parts.iter().all(is_name).then_some(Self {
            parts,
            is_everything_in,
            is_macro: without_mark.is_some(),
        })
    }

    pub(super) fn last(&self) -> &str {
        self.parts.last().map_or("", String::as_str)
    }

    pub(super) fn text(&self) -> String {
        self.parts.join("::")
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
            let can_be_macro = beyond == 0 && (name.is_macro || name.import.is_some());
            (!target.is_macro || can_be_macro).then_some(Use { name, beyond })
        };
        self.names.iter().filter_map(find).collect()
    }
}

impl Index {
    /// `packages` has the directory and manifest of each.
    pub(super) fn new(files: &[NamedFile], packages: &BTreeMap<String, String>) -> Self {
        let mut index = Self::default();
        for (directory, manifest) in packages {
            let mut all = files.iter().map(|f| f.rules);
            if let Some(name) = all.next().and_then(|rules| (rules.package)(manifest)) {
                index.packages.insert(directory.clone(), name);
            }
        }
        // Items first, because imports are read relative to them.
        for file in files {
            for scope in &file.outline.scopes {
                let Some(module) = &scope.module else {
                    continue;
                };
                let mut path = index.module_of(file);
                path.extend(module.iter().cloned());
                let entry = index.modules.entry(path).or_default();
                entry.items.extend(scope.items.iter().cloned());
            }
        }
        for file in files {
            let base = index.module_of(file);
            for scope in file.outline.scopes.iter().filter(|s| s.module.is_some()) {
                let mut path = base.clone();
                path.extend(scope.module.iter().flatten().cloned());
                let read = |import: &Path| index.imported(file, &path, scope, import);
                let imports = scope.imports.iter().map(|(n, p)| (n.clone(), read(p)));
                let imports: Vec<_> = imports.collect();
                let globs: Vec<Path> = scope.globs.iter().map(read).collect();
                let entry = index.modules.entry(path).or_default();
                entry.imports.extend(imports);
                entry.globs.extend(globs);
            }
        }
        index
    }

    /// The package of a file, and the module it is.
    fn module_of(&self, file: &NamedFile) -> Path {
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
        path.extend((file.rules.module)(inside));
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
        let same = |n: &'f Name| (n.scope, &n.path, n.is_macro, n.import.is_some());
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
        let mut path = target.parts.clone();
        if path[0] == "crate" {
            path[0].clone_from(&position.module[0]);
        }
        (position.file.rules.same_as)(&mut path);
        let start = Meaning { path, at_least: 0 };
        let all = self.follow(start, position.file.rules);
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
        let is_there = !is_known || self.exists(&end, part, &mut Seen::default()) != Some(false);
        !is_itself && is_there
    }

    fn meanings(&self, position: &Position, name: &Name) -> Vec<Meaning> {
        let rules = position.file.rules;
        let starts = self.absolute(position, name);
        let mut all: Vec<Meaning> = Vec::new();
        for start in starts {
            for meaning in self.follow(start, rules) {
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
        if let Some(path) = relative_to(&module, &name.path) {
            return vec![certain(path)];
        }
        match self.explain(position, name, module) {
            Explained::Certain(all) => all,
            Explained::ByGlobs(globs) => self.through_globs(file.rules, name, globs),
        }
    }

    /// Looks for what gives a name its meaning, from the inside out.
    fn explain(&self, position: &Position, name: &Name, module: Path) -> Explained {
        let file = position.file;
        let scopes = &file.outline.scopes;
        let (first, rest) = (&name.path[0], &name.path[1..]);
        let certain = |mut path: Path| {
            path.extend_from_slice(rest);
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

    /// What a name can mean when nothing but a glob import explains it. It can
    /// also be built in, or start with a package.
    fn through_globs(&self, rules: &NameRules, name: &Name, globs: Vec<Path>) -> Vec<Meaning> {
        let mut all: Vec<Meaning> = Vec::new();
        for mut glob in globs {
            let known = self.exists(&glob, &name.path[0], &mut Seen::default());
            if known != Some(false) {
                let at_least = if known.is_none() { glob.len() + 1 } else { 0 };
                glob.extend_from_slice(&name.path);
                all.push(Meaning {
                    path: glob,
                    at_least,
                });
            }
        }
        if all.iter().all(|m| m.at_least > 0) {
            let outside = (name.path.len() > 1).then(|| name.path.clone());
            all.extend((rules.built_in)(name).or(outside).map(|mut path| {
                (rules.same_as)(&mut path);
                Meaning { path, at_least: 0 }
            }));
        }
        all
    }

    /// The full path of an import. It can start with something next to it, or
    /// with a package.
    fn imported(&self, file: &NamedFile, module: &Path, scope: &Scope, import: &Path) -> Path {
        let mut path = import.clone();
        if let Some(path) = relative_to(module, import) {
            return path;
        }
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
        (file.rules.same_as)(&mut path);
        path
    }

    /// Is there something with this name in a module? None if only code from
    /// elsewhere could say.
    fn exists(&self, module: &Path, name: &str, seen: &mut Seen) -> Option<bool> {
        if !seen.insert((module.clone(), name.to_string())) {
            // Modules that import everything from each other add nothing new.
            return Some(false);
        }
        let Some(found) = self.modules.get(&self.end_of(module, seen)) else {
            let is_ours = self.modules.contains_key(&module[..1]);
            return is_ours.then_some(false);
        };
        if found.has(name) {
            return Some(true);
        }
        let mut answer = Some(false);
        for glob in &found.globs {
            match self.exists(glob, name, seen) {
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
    fn follow(&self, start: Meaning, rules: &NameRules) -> Vec<Meaning> {
        let mut all = vec![start];
        let mut at = 0;
        while at < all.len() && at < DEEPEST {
            let from = all[at].clone();
            for mut next in self.step(&from.path, &mut Seen::default()) {
                (rules.same_as)(&mut next.path);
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
            if let Some(import) = module.import(name) {
                let mut new = import.clone();
                new.extend_from_slice(&path[at + 1..]);
                return vec![Meaning {
                    path: new,
                    at_least: 0,
                }];
            }
            if module.items.contains(name) {
                continue;
            }
            let through = |glob: &Path| {
                let known = self.exists(glob, name, seen);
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
            return module.globs.iter().filter_map(through).collect();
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

/// The full path of one that says where it starts.
fn relative_to(module: &Path, path: &Path) -> Option<Path> {
    let mut full = match path[0].as_str() {
        "crate" => module[..1].to_vec(),
        "self" | "super" => module.clone(),
        "" => Vec::new(),
        _ => return None,
    };
    let ups = path.iter().take_while(|p| *p == "super" || *p == "self");
    let ups: Vec<&String> = ups.collect();
    for _ in ups.iter().filter(|p| **p == "super") {
        full.pop();
    }
    let rest = &path[ups.len().max(1)..];
    full.extend(rest.iter().cloned());
    Some(full)
}
