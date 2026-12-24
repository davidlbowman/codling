---
name: steer-codebase
description: Find out how a codebase does things today, choose one way for each, and write that down as rules that a tool enforces. Use when asked to discover a repo's practices, set up or change its standard, recommend linters or other tools, finish a migration, or make a codebase easier for agents to work in.
---

# Steering a codebase

Agents copy the code they find. So a codebase needs one way to do each thing, a line that says which, and a check that fails otherwise. The standard belongs to the owner. You find the facts and recommend, and they choose.

## 1. Find out what it does today

Change nothing yet. Read what is written: `CLAUDE.md`, `AGENTS.md`, `README.md`, linter and compiler settings, git hooks and CI. Then read what the code really does, starting with the files that change most. Where the two differ, say so.

For each job below that applies, find every way it is done now and count the places:

- handling errors
- calling other services, the database and the file system
- logging, metrics and tracing
- settings and secrets
- checking input
- building and passing dependencies
- state, and asynchronous work
- tests, and how they fake things
- names, and which directory things go in

Count with searches, not from memory. Give an example of each way with its path and line. Check which way recent commits use, because that is where the code is heading.

Then look at how changes spread. Pick two or three likely ones, such as adding a header to every request or a field to every log line, and list the files each would touch. If it is more than a few, find the place that is missing. Large past commits show this too:

```sh
git log --no-merges --max-count=1000 --shortstat --format='%h %s'
```

Leave out renames, formatting and dependency updates.

If `codling` is installed, `codling debt` lists tangled, copied, circular and unused code, and `codling standard` shows the rules there are already.

## 2. Recommend

Show one table: the job, the ways found with counts, the one you would keep, and what would enforce it. Say how sure you are. Put them in this order:

1. Disagreements that cause bugs: errors that get lost or shown to users, input that is not checked, data that can go stale.
2. Jobs where one change means editing many places.
3. Other jobs with two ways in the code that changes most.

How code looks comes last, or not at all.

- Keep the way that is already most common, unless it causes real problems. Being consistent matters more than being best.
- Give each choice the first of these that can enforce it:
  1. the compiler or type checker
  2. a tool the repo already has
  3. the tool made by the owners of the language or library
  4. a well-known linter
  5. a Codling rule, for what only this codebase knows
- Do not add a tool for one rule if a tool they have can do it. Check that a tool or rule exists, in its docs or by running it, before you recommend it.

| Language | Look at first |
| --- | --- |
| Rust | `[workspace.lints]`, clippy, `clippy.toml` (`disallowed-methods`, `disallowed-types`), cargo-deny |
| TypeScript | `strict` in `tsconfig.json`, oxlint or the linter it has, knip. With Effect, `@effect/tsgo` and its presets |
| Python | ruff (`flake8-tidy-imports` bans an API), and the type checker it has |
| C# | `Directory.Build.props` (`TreatWarningsAsErrors`, `AnalysisLevel`), `.editorconfig`, BannedApiAnalyzers |
| Rattle | the compiler and contracts, `#![total]` and `#![never_panics]`, and the skills in Rattle's repo |

Then ask which choices they want. Stop here until they answer.

## 3. Write it down

For each choice they made:

1. Turn on the check. Run it, and count what it finds.
2. Add one line to the file agents always read, `CLAUDE.md` or `AGENTS.md`: what to do, and what not to do. Agents follow it over the old code around them, so this matters most while old code is left. Keep it short, because every line there is read every time.
3. Make sure the check runs before a commit or in CI.

A Codling rule goes in a file of its own that `codling.toml` lists:

```toml
# codling.toml
[standard]
adapters = ["standard/team.toml"]
```

```toml
# standard/team.toml
[[rules]]
name = "fetch-in-api"
why = "Requests all over the code each handle errors differently"
fix = "Use a function from src/api"
languages = ["typescript", "tsx"]
except = ["src/api/"]
query = '''
(call_expression function: (identifier) @name (#eq? @name "fetch")) @here
'''
```

`query` is a tree-sitter query, and `@here` marks what breaks the rule. `languages` can be `csharp`, `go`, `javascript`, `python`, `rattle`, `rust`, `typescript` and `tsx`. Run `codling standard` and open a few of the places it lists. If one of them is fine, fix the rule, not the code.

## 4. Move the old code

If they want the old code moved, first build the one place that things should go through. Then move callers in small batches that each pass the tests, starting with the code that changes most, because it is copied most. After each batch, `codling check` shows whether the count went down.

Finish it. When the old way is gone, delete its helpers, its dependency and any exceptions in the rule. If it cannot be finished now, say how many places are left.

Once a rule has no violations, `codling check --strict` keeps it that way. It also works before that: it fails only if there are more violations than before.

## Changing direction

Treat a change of mind as normal. Change the old rule instead of adding one beside it, change its line in `CLAUDE.md`, and go back to step 4. Never leave both rules, because then there are two standards.
