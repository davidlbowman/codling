# Codling

Codling finds technical debt, tells you or your coding agent how to fix it, and checks that the fix worked. Your partner is a codling: a small creature that hatches from your repo, gets weaker when debt piles up, and evolves when you beat it.

> **Early development.** Everything below works when built from source. The npm package is still an older version.

## Try it

```sh
cargo install --git https://github.com/davidlbowman/codling codling
cd your-repo
codling init    # hatch your codling
codling         # see how it feels and what it is up against
```

| Command | What it does |
| --- | --- |
| `codling next` | The debt worth fixing next, as a work order. Add `--json` for agents, `--kind` for one kind of debt |
| `codling check` | What your changes did to the debt, compared with where your branch started |
| `codling watch` | Keeps your codling on screen while you work |
| `codling debt` | All debt, by kind |
| `codling team` | How strong each package in a monorepo is |
| `codling badge` | Your codling as an SVG for a README |
| `codling mcp` | Lets agents ask for work over the Model Context Protocol |
| `codling scan` | Measures every function |

It analyzes Go, JavaScript, Python, Rust and TypeScript.

## What counts as debt

| Kind | What it finds |
| --- | --- |
| Tangled | Functions that are too complex, long or nested. Plain `switch` statements, comments and long but simple functions do not count |
| Copied | Near copies, even with renamed variables. Thin wrappers do not count |
| Circular | Python, JavaScript and TypeScript files that import each other when they load. Type-only imports do not count |
| Unused | Private functions that nothing in the repo mentions, not even in a string |

**Power** goes from 0 to 100 and depends on debt per line, so a repo does not get weaker just by growing.

**Results are deterministic.** The same commit always gives the same answer. No AI model scores anything, and no code leaves your machine.

## The codling

`codling init` writes a small `codling.toml`. Commit it, and everyone on your team sees the same creature, worked out from the git history of your main branch.

- **What you fix decides what it becomes.** Untangling code, removing copies, breaking import cycles and staying healthy each lead to a different form.
- **It gets weaker, but never dies.** Evolutions are kept, and a corrupted codling recovers when debt is fixed.
- **Cheating does not work.** Adding debt just to remove it again earns nothing.

## With an agent

```sh
claude mcp add codling -- codling mcp
```

Or let it run `codling next --json`, do the work, and run `codling check`. Pass `--coverage lcov.info` (or a Go cover profile) to `next`, and it says when tests have to come first.

## In CI

Codling never blocks anyone by default. This adds a summary to each pull request's checks once the npm package is updated:

```yaml
- uses: actions/checkout@v7
  with:
    fetch-depth: 2
- uses: davidlbowman/codling@main
```

Teams that want a gate can set `strict: true`, which fails when any debt gets worse.

## Settings

```toml
# codling.toml
name = "Pomry"
since = "0dff9b7d6a19"        # the commit it hatched on
branch = "main"
ignore = ["legacy/", "*.gen.ts"]

[limits]
complexity = 12
lines = 60
nesting = 4
```

## Does the ranking work?

`codling-eval` goes back 1,500 commits in a repo, ranks the functions with debt, and checks which ones later needed bug fixes. This is the average over 20 open source repos:

| Ranking | Skill | Skill per line read | Share of the best possible top 20 |
| --- | --- | --- | --- |
| **Codling** | **45** | 16 | **65%** |
| Most changed first | 42 | **21** | 60% |
| Longest first | 41 | 1 | 60% |
| Most complex first | 34 | 5 | 56% |
| Random | 1 | 0 | 36% |

Skill is 0 for random order and 100 for perfect foresight. Two warnings:

- **The lead is small.** The formula was chosen with these same repos. An earlier version, tested on eight repos it had never seen, scored 39 where longest first scored 45.
- **It only predicts bug fixes.** That does not show that a function is worth refactoring. A commit counts as a fix if its message says so.

```sh
cargo run --release -p codling-eval -- path/to/repo
```

## Do the work orders help an agent?

Claude Sonnet 5.6 did six refactoring tasks in Django and Celery, each twice on fresh copies. The guided agent got the work order and could run `codling check`. The plain agent was only told which function to refactor.

| Agent | Tests still pass | Debt removed | New debt added | Cost |
| --- | --- | --- | --- | --- |
| **With Codling** | 6 of 6 | **98%** | none | $1.96 |
| Without | 6 of 6 | 70% | a little, in 2 tasks | $1.18 |

- **Codling measured the debt, and only the guided agent could see that measure.** So this shows that agents finish the job Codling describes, not that people prefer the result.
- **It is a small test:** one run per task, and only the tests closest to each change. We dropped a seventh task after it showed that Codling wrongly flagged thin wrappers as copies. That is now fixed.

The script and tasks are in [`evals/agent`](evals/agent). Running them starts real agents, which costs money.

## Contributing

Codling is open source, but it does not take outside contributions. You are free to fork it. [ARCHITECTURE.md](ARCHITECTURE.md) explains how the code is organized.

## License

MIT
