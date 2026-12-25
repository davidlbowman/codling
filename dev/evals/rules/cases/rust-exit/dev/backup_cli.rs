use std::path::{Path, PathBuf};
use std::process;

pub struct Plan {
    pub source: PathBuf,
    pub target: PathBuf,
}

pub fn plan(arguments: &[String]) -> Plan {
    let [source, target] = arguments else {
        eprintln!("usage: backup SOURCE TARGET");
        process::exit(2); //~
    };
    let plan = Plan { source: source.into(), target: target.into() };
    if is_inside(&plan.target, &plan.source) {
        eprintln!("the target is inside the source");
        process::exit(1); //~
    }
    plan
}

fn is_inside(inner: &Path, outer: &Path) -> bool {
    inner.starts_with(outer)
}

pub fn name(plan: &Plan) -> String {
    let source = plan.source.file_name().unwrap_or_default();
    format!("{}.tar", source.to_string_lossy())
}
