use std::fmt::{self, Write};

pub struct Column {
    pub name: String,
    pub kind: &'static str,
}

const PREAMBLE: &str = "#![allow(dead_code)]\n// Generated, do not edit.\n";

pub fn table(name: &str, columns: &[Column]) -> Result<String, fmt::Error> {
    let mut out = String::from(PREAMBLE);
    writeln!(out, "#[allow(non_camel_case_types)]")?;
    writeln!(out, "pub struct {name} {{")?;
    for column in columns {
        writeln!(out, "    pub {}: {},", column.name, column.kind)?;
    }
    writeln!(out, "}}")?;
    Ok(out)
}

#[expect(clippy::implicit_hasher)]
pub fn tables(
    all: &std::collections::HashMap<String, Vec<Column>>,
) -> Result<String, fmt::Error> {
    let mut names: Vec<&String> = all.keys().collect();
    names.sort();
    names.into_iter().map(|name| table(name, &all[name])).collect()
}
