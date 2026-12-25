# Codling

Building new things is fun, so debt gets ignored. Codling makes you feel it. A small creature hatches from your repo. It gets hurt when debt piles up, and it is proud when you beat it. Codling also finds the debt, sends your coding agent to fix it, and checks that the fix worked.

> **Early development.** Everything below works when built from source. The npm package is still an older version.

## Try it

```sh
cargo install --git https://github.com/davidlbowman/codling codling
cd your-repo
codling init    # hatch your codling
codling         # see how it feels and what it is up against
codling fix     # send your agent to fight the worst debt
codling hook    # let it react to each commit you make
```

| Command | What it does |
| --- | --- |
| `codling fix` | Sends your coding agent to fix the worst debt, then runs your tests and measures the result |
| `codling steer` | Sends your coding agent to settle on one way to do something, enforce it and move the old code over. `--plan` only recommends |
| `codling next` | The debt worth fixing next, as a work order. Add `--json` for agents, `--kind` for one kind of debt |
| `codling check` | What your changes did to the debt, compared with where your branch started |
| `codling standard` | What your codebase does one way, what is still mixed, and how much old code is left |
| `codling skill` | Adds a skill that helps your agent find what is mixed, and helps you choose |
| `codling hook` | Shows your codling after each commit, on your computer only |
| `codling watch` | Keeps your codling on screen while you work |
| `codling debt` | All debt, by kind |
| `codling team` | How strong each package in a monorepo is |
| `codling badge` | Your codling as an SVG for a README |
| `codling mcp` | Lets agents ask for work over the Model Context Protocol |
| `codling scan` | Measures every function |

It analyzes C#, Go, JavaScript, Python, Rattle, Rust and TypeScript. In Rattle, it reads the code and leaves out the proofs. Submodules, `node_modules`, generated files and everything in `.gitignore` are left out.

## What counts as debt

| Kind | What it finds |
| --- | --- |
| Tangled | Functions that are too complex, long or nested. Plain `switch` statements, comments and long but simple functions do not count |
| Copied | Near copies, even with renamed variables. Thin wrappers do not count |
| Circular | Python, JavaScript and TypeScript files that import each other when they load. Type-only imports do not count |
| Unused | Private functions that nothing in the repo mentions, not even in a string |

**Power** goes from 0 to 100 and depends on debt per line, so a repo does not get weaker just by growing.

**Results are deterministic.** The same commit always gives the same answer. No AI model scores anything. Codling itself never sends your code anywhere.

## The codling

`codling init` writes a small `codling.toml`. Commit it, and everyone on your team sees the same creature, worked out from the git history of your main branch.

- **What you fix decides what it becomes.** Untangling code, removing copies, breaking import cycles and staying healthy each lead to a different form.
- **It gets weaker, but never dies.** Evolutions are kept, and a corrupted codling recovers when debt is fixed.
- **Cheating does not work.** Adding debt just to remove it again earns nothing.

## Fixing debt with your agent

`codling fix` runs [Claude Code](https://claude.com/claude-code) on your own account:

1. It runs your tests, if you set `test` in `codling.toml`.
2. It gives the agent one work order.
3. It runs the tests again and measures the debt. What the agent says does not count.
4. It shows how your codling feels about it.

You do not have to commit anything first, and nothing gets committed for you. If you have changes of your own, Codling keeps them apart and shows how to see or undo only what the agent did.

Use `--dry-run` to read the task without starting anything. Use `--agent "codex exec"` or `CODLING_AGENT` for any other agent that reads its task from standard input.

Your agent sends code to its own provider, as it always does. It can edit files and run your test command without asking, so only use this in repos you trust.

## Your standards

Agents copy the code they find, so a codebase should do each thing one way. [The philosophy](docs/PHILOSOPHY.md) says why. Codling does not decide which way is best. It helps you choose one, and keeps you to it.

**Start here:**

```sh
codling onboard --dry-run    # what would be added
codling onboard              # adds it, and commits nothing
```

Codling tries every standard it has for your languages. It writes down the ones that are true already, and the ones that are not true yet, where old code can stay but nothing new gets added. Some say that one place does a job, such as "nothing but `crates/store/src` talks to the database". Codling finds that place if there is one, and asks you if there is not:

```sh
codling standard add rust-clock --home crates/app/src/clock.rs
```

Commit the ones you agree with, and remove or change the rest. Most of the library is for Rust so far, and much of it is what codebases such as cargo, ruff, uv and rust-analyzer enforce. Each file says which.

Then find what only your codebase needs:

**1. Find what is mixed.** Run `codling skill`, then `/steer-codebase` in Claude Code. Or let an agent do it alone:

```sh
codling steer --plan
```

**2. Choose.** Codling counts every way, so you decide with numbers:

```sh
codling standard                          # what is mixed, decided and left
codling standard use http-client request  # choose one, and ban the rest
```

**3. Hold it.** `codling check --strict` fails when a change adds something that is banned. What is already there can stay for now. Your agents are told in `CLAUDE.md` or `AGENTS.md`.

**4. Finish it.** Old code moves without an agent where it can:

```sh
codling standard move http-client --dry-run
codling standard move http-client
```

For that, a standard says what goes in its place, with `swap` or `rewrite`. The same code always gives the same result, and a file that would no longer parse is left alone. `codling steer` does this first, puts it back if your tests fail, and sends your agent only for what is left.

**5. Grow.** Add the next one. When you find a better way, choose it, and the old choice becomes the old code.

Each standard is one file, so adding or deleting the file is all it takes. The `intent` is for people to agree on. The rest is what Codling enforces: the same code always gives the same answer, and no AI decides what counts.

```toml
# codling/clock.toml
intent = "Tests control the time, because code never reads it directly."

in = ["crates/*/src"]
use = "crate::clock::now"
ban = ["std::time::Instant::now"]
```

A Rust standard can also ban a lint by name, such as `clippy::redundant_clone`. Codling runs clippy, lets old findings stay, and stops new ones. `codling standard move` uses the fixes that clippy has.

In Rust, Rattle and Python, Codling follows imports, renames and re-exports to find every place that means a banned name, such as `std::process::Command`, `subprocess.*` or `print`. For other languages, describe the code with a [tree-sitter query](https://tree-sitter.github.io/tree-sitter/using-parsers/queries/), or give the command of a tool that can `check` it. Codling refuses a standard that it cannot enforce. [The skill](crates/cli/skills/steer-codebase/SKILL.md) lists every field, and your agent can write these for you.

You can borrow standards too. They are copied, with a note of where they are from, so nobody can change them under you:

```sh
codling standard add ../other-repo        # everything in its codling/
codling standard add rust                 # all that come with Codling for Rust
codling standard remove rust-unwrap
```

Standards are separate from health, so going against one does not change power.

### Without anyone there

```sh
codling steer --allow "cargo clippy"        # decide on one thing, and finish it
codling steer --job "handling errors"       # say what it is about
```

It only counts if your tests pass, there is no more debt than before, old code went away, agents are told, and nobody loosened a standard. Codling measures all of that. The agent has no say in it. Name each command the agent may run with `--allow`, such as your linter.

## With any agent over MCP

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

Teams that want a gate can set `strict: true`, which fails when any debt gets worse or a change adds code that goes against a standard.

## Settings

```toml
# codling.toml
name = "Pomry"
since = "0dff9b7d6a19"        # the commit it hatched on
branch = "main"
test = "npm test"              # lets `codling fix` check its work
clippy = "cargo xwin clippy --workspace --target x86_64-pc-windows-msvc"  # if `cargo clippy` does not work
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

The script and tasks are in [`dev/evals/agent`](dev/evals/agent). Running them starts real agents, which costs money.

## Contributing

Codling is open source, but it does not take outside contributions. You are free to fork it. [The architecture](docs/ARCHITECTURE.md) explains how the code is organized.

## License

MIT
