use crate::args::CheckArgs;
use crate::output::{print, print_json};
use crate::repo::Repo;
use crate::reports::check::{check, write_markdown, write_text};
use anyhow::Result;
use std::process::ExitCode;

/// Shows what changed. Fails if anything got worse, but only if asked to.
pub fn run(repo: &Repo, args: &CheckArgs) -> Result<ExitCode> {
    let report = check(repo, args.base.as_deref())?;
    if args.json {
        print_json(&report)?;
    } else if args.markdown {
        print(|out| write_markdown(out, &report))?;
    } else {
        print(|out| write_text(out, &report))?;
    }
    let fails = args.strict && report.got_worse();
    Ok(if fails {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}
