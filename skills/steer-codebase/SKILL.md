---
name: steer-codebase
description: Find out what a codebase does in more than one way, help its owner choose one way for each, write that down as a file in standards/, and move the old code over. Use when asked to set up, find, choose, borrow, change or finish a standard, discover a repo's practices, recommend linters, or stop agents from copying old patterns.
---

# Steering a codebase

Agents copy the code they find. So a codebase needs one way to do each thing, a line that says which, and a check that fails otherwise. The standard belongs to the owner. You find the facts and recommend, and they choose.

Start small. One standard that is finished beats ten that are half done.

## 1. Find out what is mixed

Run `codling standard` first. It shows what is decided already, and what still has old code. Finishing one of those usually comes before starting another.

Read what is written: `CLAUDE.md`, `AGENTS.md`, `README.md`, linter and compiler settings, and CI. Then read what the code really does, starting with the files that change most. For each job below that applies, find every way it is done now:

- handling errors
- calling other services, the database and the file system
- logging, metrics and tracing
- settings and secrets
- checking input
- building and passing dependencies
- state, and asynchronous work
- tests, and how they fake things
- names, and which directory things go in

Then look at how changes spread. Pick two or three likely ones, such as adding a header to every request, and list the files each would touch. If it is more than a few, the place they should all go through is missing. That is a standard too.

Put what you found in this order:

1. Differences that cause bugs: errors that get lost or shown to users, input that is not checked, data that can go stale.
2. Jobs where one change means editing many places.
3. Other jobs with two ways in the code that changes most.

How code looks comes last, or not at all.

## 2. Let Codling count, then let them choose

Write a file in `standards/` for each of the first few, at most three, without `use`:

```toml
# standards/http-client.toml
job = "Calling other services"
why = "Each fetch handles errors and retries differently"
languages = ["typescript", "tsx"]

[ways.client]
how = "Use a function from src/api"
query = '''
(import_statement source: (string) @from (#match? @from "src/api")) @here
'''

[ways.fetch]
how = "calling `fetch`"
except = ["src/api/"]
query = '''
(call_expression function: (identifier) @name (#eq? @name "fetch")) @here
'''
```

`query` is a tree-sitter query, and `@here` marks the place to count. For the way you would choose, write `how` as an instruction. For the others, name what people do now. `languages` can be `csharp`, `go`, `javascript`, `python`, `rattle`, `rust`, `typescript` and `tsx`.

| Field | What it does |
| --- | --- |
| `files` | Only look in these paths, written as in `.gitignore` |
| `include_tests` | Also look in tests, demos and benchmarks, also in Rust `#[cfg(test)]` |
| `checked_by` | Another tool that fails when someone goes against it |
| `except`, in a way | Paths where that way is fine |
| `inside`, in a way | A second query. Only code within its `@here` counts |
| `rewrite`, in a way | What to write in place of the `@here` code. `@name` stands for what the query captured, `@@` for a plain `@` |
| `import`, in a way | A line the rewritten code needs at the top of the file |
| `allowed_per_function`, in a way | How many are fine in one function |

Keep queries short. If one needs more than a few lines, count something simpler that finds most places. Tests are left out already, also ones in the same file. The way you would choose can go without a `query` when it is hard to count.

Run `codling standard --top 20` and open a few of the places. If one should not count, fix the query. Never report a count that you did not check.

If a tool can check it better than a query, set `checked_by`, leave out `query`, and turn the tool on. Use the first of these that can: the compiler, a tool the repo already has, the tool made by the owners of the language or library, a well-known linter. Check in its docs or by running it that the rule exists.

| Language | Look at first |
| --- | --- |
| Rust | `[workspace.lints]`, clippy, `clippy.toml` (`disallowed-methods`, `disallowed-types`), cargo-deny |
| TypeScript | `strict` in `tsconfig.json`, oxlint or the linter it has, knip. With Effect, `@effect/tsgo` and its presets |
| Python | ruff (`flake8-tidy-imports` bans an API), and the type checker it has |
| C# | `Directory.Build.props` (`TreatWarningsAsErrors`, `AnalysisLevel`), `.editorconfig`, BannedApiAnalyzers |
| Rattle | the compiler and contracts, `#![total]` and `#![never_panics]`, and the skills in Rattle's repo |

Then show the counts, and say which way you would choose and how sure you are. Prefer the way that is already most common, unless it causes real problems, because being consistent matters more than being best. Ask them to choose, and stop here until they answer.

They can also borrow a standard. `codling standard add` copies one from a file, another repo on this computer, or the few that come with Codling.

## 3. Hold it

`codling standard use http-client client` writes down the choice, and tells agents in `CLAUDE.md` or `AGENTS.md`. From then on `codling check --strict` fails when a change adds an old place, while the ones already there can stay for now. Make sure it runs in CI or before a commit.

Never edit the block in `CLAUDE.md` by hand. Change the file in `standards/` and run `codling standard sync`.

## 4. Move the old code

If they want the old code moved, first build the one place that things should go through. Then let Codling move as much as it can. The same change in many places is a job for a `rewrite`, not for you:

```toml
[ways.fetch]
how = "calling `fetch`"
except = ["src/api/"]
query = '''
(call_expression function: (identifier) @name (#eq? @name "fetch")
  arguments: (arguments . (_) @url .)) @here
'''
rewrite = "request(@url)"
import = 'import { request } from "@/api/client";'
```

Only write one when the new code does the same as the old code everywhere the query matches. Capture less, or split a way in two, until that is true. Here, only calls with one argument match, so calls with options are another way, without a `rewrite`. Run `codling standard move http-client --dry-run`, then without `--dry-run`, then read the diff and run the tests.

Move by hand only what differs from place to place, in small batches that each pass the tests, starting with the code that changes most, because it is copied most. `codling standard` shows how many places are left.

Finish it. When the old way is gone, delete its helpers, its dependency and any exceptions. If it cannot be finished now, say how many places are left.

## Changing direction

Treat a change of mind as normal. To choose another way, run `codling standard use` again. For a better way that is not there yet, add it to `[ways]` first, then use it. The old choice becomes old code, and Codling counts down from there. Never add a second standard for the same job. To drop one, use `codling standard remove`.
