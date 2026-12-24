use crate::output::{print, write_first};
use crate::repo::Repo;
use anyhow::Result;
use codling_core::{Assessment, format_debt, format_power, health_by_package};
use std::cmp::Reverse;

/// Every package has its own strength.
pub(crate) fn run(repo: &Repo, top: usize) -> Result<()> {
    let scan = repo.scan()?;
    let assessment = Assessment::new(&scan, &repo.settings.limits);
    let mut packages: Vec<_> = health_by_package(&scan, &assessment)
        .into_iter()
        .filter(|(_, health)| health.lines > 0)
        .collect();
    // The sort is stable, so equal ones stay in path order.
    packages.sort_by_key(|(_, health)| (health.power(), Reverse(health.debt.total())));
    print(|out| {
        writeln!(out, "{} packages, weakest first\n", packages.len())?;
        writeln!(out, "  power     debt    lines  package")?;
        let rows = packages.iter().map(|(path, health)| {
            format!(
                "{:>5}  {:>7}  {:>7}  {path}",
                format_power(health.power()),
                format_debt(health.debt.total()),
                health.lines
            )
        });
        write_first(out, top, rows)
    })
}
