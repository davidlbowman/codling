use crate::args::NextArgs;
use crate::output::{print, print_json};
use crate::repo::Repo;
use crate::reports::next::{find_work, write_report};
use anyhow::Result;

/// Shows the debt worth fixing next.
pub(crate) fn run(repo: &Repo, args: &NextArgs) -> Result<()> {
    let report = find_work(repo, &args.query)?;
    if args.json {
        print_json(&report)
    } else {
        print(|out| write_report(out, &report))
    }
}
