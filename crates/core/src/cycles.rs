//! Files that need each other to load, directly or through other files.

use crate::{Language, Scan, is_test};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Cycle {
    /// The shortest way around. The last file imports the first.
    pub steps: Vec<Link>,
    /// Every file tangled up in it, which may be more than one cycle.
    pub files: Vec<String>,
    /// Which step takes the fewest names, so is probably easiest to cut.
    pub weakest: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Link {
    pub path: String,
    /// Line of the import that leads to the next step.
    pub line: usize,
    pub names: Vec<String>,
}

type Edges = Vec<BTreeMap<usize, (usize, Vec<String>)>>;

/// Largest first.
pub fn cycles(scan: &Scan) -> Vec<Cycle> {
    let edges = edges(scan);
    let mut cycles: Vec<Cycle> = components(&edges)
        .into_iter()
        .filter(|c| c.len() > 1)
        .map(|members| cycle(scan, &edges, &members))
        .collect();
    cycles.sort_by(|a, b| (b.files.len(), &a.files).cmp(&(a.files.len(), &b.files)));
    cycles
}

fn edges(scan: &Scan) -> Edges {
    let paths: HashMap<&str, usize> = scan
        .files
        .iter()
        .enumerate()
        .map(|(i, f)| (f.path.as_str(), i))
        .collect();
    let modules = python_modules(&paths);
    scan.files
        .iter()
        .enumerate()
        .map(|(from, file)| {
            let mut edges: BTreeMap<usize, (usize, Vec<String>)> = BTreeMap::new();
            if is_test(&file.path) {
                return edges;
            }
            for import in &file.imports {
                let targets = if file.language == Language::Python {
                    python_targets(&file.path, &import.from, &import.names, &modules)
                } else {
                    let target = script_target(&file.path, &import.from, &paths);
                    target
                        .map(|t| (t, import.names.clone()))
                        .into_iter()
                        .collect()
                };
                for (to, names) in targets {
                    if to != from {
                        let edge = edges.entry(to).or_insert((import.line, Vec::new()));
                        edge.1.extend(names);
                    }
                }
            }
            edges
        })
        .collect()
}

/// Resolves `./x` the way bundlers do. Aliases from settings are not known.
fn script_target(from: &str, import: &str, paths: &HashMap<&str, usize>) -> Option<usize> {
    if !import.starts_with('.') {
        return None;
    }
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for part in import.split('/') {
        match part {
            "." | "" => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    let base = parts.join("/");
    let find = |path: &str| paths.get(path).copied();
    // TypeScript sources import each other by their compiled names.
    let source = [
        (".js", ".ts"),
        (".js", ".tsx"),
        (".mjs", ".mts"),
        (".jsx", ".tsx"),
    ]
    .iter()
    .find_map(|(js, ts)| find(&format!("{}{ts}", base.strip_suffix(js)?)));
    let extensions = [
        "ts", "tsx", "mts", "js", "jsx", "mjs", "cjs", "vue", "svelte",
    ];
    find(&base).or(source).or_else(|| {
        extensions
            .iter()
            .map(|e| format!("{base}.{e}"))
            .chain(extensions.iter().map(|e| format!("{base}/index.{e}")))
            .find_map(|path| find(&path))
    })
}

/// Module names by file. A package's name starts at the highest directory that
/// has an `__init__.py`.
fn python_modules(paths: &HashMap<&str, usize>) -> HashMap<String, usize> {
    let mut modules = HashMap::new();
    let mut files: Vec<_> = paths.iter().filter(|(p, _)| p.ends_with(".py")).collect();
    files.sort();
    for (path, file) in files {
        let name = module_name(path, |directory| {
            paths.contains_key(format!("{directory}/__init__.py").as_str())
        });
        modules.entry(name).or_insert(*file);
    }
    modules
}

fn module_name(path: &str, is_package: impl Fn(&str) -> bool) -> String {
    let path = path.trim_end_matches(".py").trim_end_matches("/__init__");
    let mut start = path.rfind('/').map_or(0, |i| i + 1);
    while start > 0 && is_package(&path[..start - 1]) {
        start = path[..start - 1].rfind('/').map_or(0, |i| i + 1);
    }
    path[start..].replace('/', ".")
}

fn python_targets(
    from: &str,
    import: &str,
    names: &[String],
    modules: &HashMap<String, usize>,
) -> Vec<(usize, Vec<String>)> {
    let bare = import.trim_start_matches('.');
    let dots = import.len() - bare.len();
    let module = if dots == 0 {
        bare.to_string()
    } else {
        let Some(own) = own_module(from, modules) else {
            return Vec::new();
        };
        let mut parts: Vec<&str> = own.split('.').collect();
        let up = dots - usize::from(from.ends_with("__init__.py"));
        parts.truncate(parts.len().saturating_sub(up));
        if !bare.is_empty() {
            parts.push(bare);
        }
        parts.join(".")
    };
    let mut targets = Vec::new();
    let mut rest = Vec::new();
    for name in names {
        // `from shop import cart` can mean the module `shop/cart.py`.
        match modules.get(&format!("{module}.{name}")) {
            Some(file) => targets.push((*file, vec![name.clone()])),
            None => rest.push(name.clone()),
        }
    }
    if (names.is_empty() || !rest.is_empty())
        && let Some(file) = modules.get(&module)
    {
        targets.push((*file, rest));
    }
    targets
}

/// The longest suffix of the path that is a known module.
fn own_module(path: &str, modules: &HashMap<String, usize>) -> Option<String> {
    let path = path.trim_end_matches(".py").trim_end_matches("/__init__");
    let mut name = path.replace('/', ".");
    loop {
        if modules.contains_key(&name) {
            return Some(name);
        }
        name = name.split_once('.')?.1.to_string();
    }
}

/// Tarjan's strongly connected components, without recursion.
fn components(edges: &Edges) -> Vec<Vec<usize>> {
    const UNSEEN: usize = usize::MAX;
    let (mut order, mut low) = (vec![UNSEEN; edges.len()], vec![0; edges.len()]);
    let mut on_stack = vec![false; edges.len()];
    let (mut stack, mut found, mut next) = (Vec::new(), Vec::new(), 0);
    for start in 0..edges.len() {
        if order[start] != UNSEEN {
            continue;
        }
        let mut calls = vec![(start, edges[start].keys())];
        order[start] = next;
        low[start] = next;
        next += 1;
        stack.push(start);
        on_stack[start] = true;
        while let Some((node, targets)) = calls.last_mut() {
            let node = *node;
            if let Some(&target) = targets.next() {
                if order[target] == UNSEEN {
                    order[target] = next;
                    low[target] = next;
                    next += 1;
                    stack.push(target);
                    on_stack[target] = true;
                    calls.push((target, edges[target].keys()));
                } else if on_stack[target] {
                    low[node] = low[node].min(order[target]);
                }
                continue;
            }
            calls.pop();
            if let Some((parent, _)) = calls.last() {
                low[*parent] = low[*parent].min(low[node]);
            }
            if low[node] == order[node] {
                let at = stack.iter().rposition(|n| *n == node).unwrap_or(0);
                let mut members = stack.split_off(at);
                members.iter().for_each(|m| on_stack[*m] = false);
                members.sort_unstable();
                found.push(members);
            }
        }
    }
    found
}

fn cycle(scan: &Scan, edges: &Edges, members: &[usize]) -> Cycle {
    let inside: HashSet<usize> = members.iter().copied().collect();
    let shortest = members
        .iter()
        // A few starting points are enough, and huge tangles stay fast.
        .take(200)
        .filter_map(|start| shortest(edges, &inside, *start))
        .min_by_key(Vec::len)
        .unwrap_or_default();
    let steps: Vec<Link> = shortest
        .iter()
        .enumerate()
        .map(|(i, file)| {
            let to = shortest[(i + 1) % shortest.len()];
            let (line, names) = &edges[*file][&to];
            Link {
                path: scan.files[*file].path.clone(),
                line: *line,
                names: names.clone(),
            }
        })
        .collect();
    // No names means the whole module, which is the hardest to cut.
    let weight = |s: &Link| match s.names.len() {
        0 => usize::MAX,
        n => n,
    };
    Cycle {
        weakest: (0..steps.len())
            .min_by_key(|i| weight(&steps[*i]))
            .unwrap_or(0),
        steps,
        files: members
            .iter()
            .map(|m| scan.files[*m].path.clone())
            .collect(),
    }
}

/// The shortest way from a file back to itself.
fn shortest(edges: &Edges, inside: &HashSet<usize>, start: usize) -> Option<Vec<usize>> {
    let mut came_from: HashMap<usize, usize> = HashMap::new();
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        for &to in edges[node].keys().filter(|t| inside.contains(t)) {
            if to == start {
                let mut path = vec![node];
                while let Some(before) = came_from.get(path.last()?) {
                    path.push(*before);
                }
                path.reverse();
                return Some(path);
            }
            came_from.entry(to).or_insert_with(|| {
                queue.push_back(to);
                node
            });
        }
    }
    None
}
