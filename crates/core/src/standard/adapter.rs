//! Adapters are files full of rules. The built-in ones use the same format as
//! the ones people write.

use super::StandardSettings;
use super::rule::{Rule, RuleSource};
use crate::paths::stem;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::io;
use std::path::Path;

pub(super) const BUILT_IN: [(&str, &str); 2] = [
    ("react", include_str!("adapters/react.toml")),
    ("typescript", include_str!("adapters/typescript.toml")),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AdapterFile {
    rules: Vec<RuleSource>,
}

/// Rules that are turned on, in the order of their adapters.
pub(super) fn read_rules(root: &Path, settings: &StandardSettings) -> io::Result<Vec<Rule>> {
    let mut choices: BTreeMap<&str, bool> = settings
        .rules
        .iter()
        .map(|(id, on)| (id.as_str(), *on))
        .collect();
    let mut chosen = Vec::new();
    for adapter in &settings.adapters {
        for (id, source) in read_adapter(root, adapter)? {
            if choices.remove(id.as_str()).unwrap_or(true) {
                chosen.push(Rule::new(id, source)?);
            }
        }
    }
    // Single rules can be picked from built-in adapters that are not listed.
    for (name, _) in BUILT_IN {
        if !choices.keys().any(|id| id.starts_with(name)) {
            continue;
        }
        for (id, source) in read_adapter(root, name)? {
            if choices.remove(id.as_str()) == Some(true) {
                chosen.push(Rule::new(id, source)?);
            }
        }
    }
    match choices.keys().next() {
        Some(id) => Err(io::Error::other(format!("there is no rule called {id}"))),
        None => Ok(chosen),
    }
}

/// Rules with their ids, such as `react/many-states`.
fn read_adapter(root: &Path, adapter: &str) -> io::Result<Vec<(String, RuleSource)>> {
    let fail = |e: &dyn std::fmt::Display| io::Error::other(format!("adapter {adapter}: {e}"));
    let built_in = BUILT_IN.iter().find(|(name, _)| *name == adapter);
    let (name, text) = match built_in {
        Some((name, text)) => (*name, text.to_string()),
        None if adapter.ends_with(".toml") => {
            let text = std::fs::read_to_string(root.join(adapter)).map_err(|e| fail(&e))?;
            (stem(adapter), text)
        }
        None => {
            let names = BUILT_IN.map(|(name, _)| name).join(", ");
            return Err(fail(&format!("use one of {names}, or a path to a .toml")));
        }
    };
    let file: AdapterFile = toml::from_str(&text).map_err(|e| fail(&e))?;
    let rules = file.rules.into_iter();
    Ok(rules
        .map(|rule| (format!("{name}/{}", rule.name), rule))
        .collect())
}
