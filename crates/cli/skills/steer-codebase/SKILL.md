---
name: steer-codebase
description: Find out what a codebase does in more than one way, help its owner choose one way for each, write that down as a file in codling/, and move the old code over. Use when asked to set up, find, choose, borrow, change or finish a standard, discover a repo's practices, recommend linters, or stop agents from copying old patterns.
---

# Steering a codebase

Agents copy the code they find. So a codebase needs one way to do each thing, and a check that fails otherwise. The standard belongs to the owner. You find the facts and recommend, and they choose.

Codling measures, and you never do. A standard is data that gives the same answer every time, not advice. If you cannot write it that way, it is not a standard yet, so say so and leave it out.

Start small. One standard that is finished beats ten that are half done.

## 1. Find out what is mixed

If there is no `codling/` yet, run `codling onboard`. It writes down every standard that comes with Codling and fits, so you do not have to look for those. Tell the owner what it added, and let them say which to keep. For each job it calls scattered, find out where it should go: `codling standard add rust-clock --home PATH`.

Then run `codling standard`. It shows what is decided already, and what still has old code. Finishing one of those usually comes before starting another.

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

Write a file in `codling/` for each of the first few, at most three. List the ways there are now in `options`:

```toml
# codling/clock.toml
intent = "Tests control the time, because code never reads it directly."
in = ["crates/*/src"]
options = ["std::time::Instant::now", "crate::clock::now"]
```

In Rust and Rattle, give the full path of a function, type, module or macro (`std::println!`). `a::b::*` is everything directly in `a::b`, but each thing in it can still use itself. Codling follows imports, renames and re-exports, so it finds every place that names it. It cannot see a method that is called with a dot, or what a `type` alias stands for, so ban its type, or let a compiler check it.

In Python, give the name as Python writes it, such as `os.getenv`, `subprocess.*` or the built-in `print`. `httpx.Client()` is only where it is called or a class is built on it, and not where a type mentions it. `a[b]` counts as `a.__getitem__`, and `a[b] = c` as `a.__setitem__`, so `os.environ.__getitem__` leaves out code that sets a variable. Codling finds nothing when it cannot be sure, such as after `from library import *`, or when a name is given a second time. It cannot see `getattr`, a method of a value whose class only a type checker knows, or another name for a function, as in `run = subprocess.run`.

For other languages, or for how code looks, describe it with a [tree-sitter query](https://tree-sitter.github.io/tree-sitter/using-parsers/queries/), where `@here` marks the place to count:

```toml
# codling/http-client.toml
intent = "Every request handles errors and retries the same way."
except = ["src/api"]
options = ["request", "fetch"]

[find.request]
languages = ["typescript", "tsx"]
query = '''
(call_expression function: (identifier) @name (#eq? @name "request")) @here
'''

[find.fetch]
languages = ["typescript", "tsx"]
query = '''
(call_expression function: (identifier) @name (#eq? @name "fetch")) @here
'''
```

| Field | What it does |
| --- | --- |
| `intent` | What the owner wants and why, in one sentence. For people, and never part of what counts |
| `in`, `except` | Paths, written as in `.gitignore` |
| `options` | The ways there are, while nobody has decided |
| `use`, `ban` | What was decided. `use` can be left out |
| `check` | A command that has to succeed, for what only another tool can see |
| `tests` | `true` to also look in tests, demos and benchmarks |
| `swap` | A name that can take the place of a banned one everywhere |
| `find.NAME` | A query, with `languages`. These go in it: |
| `inside` | A second query. Only code within its `@here` counts |
| `contains.NAME` | A query that has to match somewhere in the code captured as `@NAME`, however deep |
| `unless.NAME` | One that must not match there |
| `allowed_per_function` | How many are fine in one function |
| `rewrite`, `import` | What to write in place of the `@here` code, and a line that needs at the top of the file |

Captures whose names start with `same.` have to be the same text in all queries of a `find`. That is how to follow a variable: the `query` finds `setA()`, and `inside` finds where `@same.setter` was declared. In JavaScript, TypeScript and Python, queries see renamed imports under their real names, so `useEffect` also finds `import { useEffect as run }`. The conditions in one pattern hold for all of its `[ ]` branches, so write separate patterns if they differ.

Write the `intent` as what is true once the standard holds, not as a rule. The owner has to agree with it, so ask about it too. Then check that `ban` really stops what the `intent` is about, and say so if it only covers a part. `languages` can be `csharp`, `go`, `javascript`, `python`, `rattle`, `rust`, `typescript` and `tsx`. Keep queries short. Tests are left out already, also ones in the same file.

Run `codling standard --top 20` and open a few of the places. If one should not count, fix the query. Never report a count that you did not check.

In Rust, ban a lint by its full name where there is one, such as `clippy::redundant_clone` or `rust::unreachable_pub`. Codling runs clippy for it, counts each place, and `codling standard move` applies the fixes that clippy has. Prefer this to a query, because lints know types.

If another tool knows more than that, give its command as `check` and turn it on. Use the first of these that can: the compiler, a tool the repo already has, the tool made by the owners of the language or library, a well-known linter. Check in its docs or by running it that the rule exists. `codling check --strict` runs the command.

| Language | Look at first |
| --- | --- |
| Rust | `[workspace.lints]`, clippy, `clippy.toml` (`disallowed-methods`, `disallowed-types`), cargo-deny |
| TypeScript | `strict` in `tsconfig.json`, oxlint or the linter it has, knip. With Effect, `@effect/tsgo` and its presets |
| Python | ruff (`flake8-tidy-imports` bans an API), and the type checker it has |
| C# | `Directory.Build.props` (`TreatWarningsAsErrors`, `AnalysisLevel`), `.editorconfig`, BannedApiAnalyzers |
| Rattle | the compiler and contracts, `#![total]` and `#![never_panics]`, and the skills in Rattle's repo |

Then show the counts, and say which way you would choose and how sure you are. Prefer the way that is already most common, unless it causes real problems, because being consistent matters more than being best. Ask them to choose, and stop here until they answer.

They can also borrow a standard. `codling standard add` copies one from a file, another repo on this computer, or the ones that come with Codling.

## 3. Hold it

`codling standard use http-client request` puts it in `use`, and everything else in `ban`. It also tells agents in `CLAUDE.md` or `AGENTS.md`, in words made from the fields. From then on `codling check --strict` fails when a change adds an old place, while the ones already there can stay for now. Make sure it runs in CI or before a commit.

Never edit the block in `CLAUDE.md` by hand. Change the file in `codling/` and run `codling standard sync`.

## 4. Move the old code

If they want the old code moved, first build the one place that things should go through. Then let Codling move as much as it can. The same change in many places is a job for a codemod, not for you.

In Rust and Rattle, `swap` puts one name in the place of another, and fixes the imports:

```toml
[swap]
"std::time::Instant::now" = "crate::clock::now"
```

With a query, `rewrite` says what to write. `@name` stands for what the query captured, and `@@` for a plain `@`:

```toml
[find.fetch]
languages = ["typescript", "tsx"]
query = '''
(call_expression function: (identifier) @name (#eq? @name "fetch")
  arguments: (arguments . (_) @url .)) @here
'''
rewrite = "request(@url)"
import = 'import { request } from "@/api/client";'
```

Only do this when the new code does the same as the old code everywhere it matches. Capture less, or split it in two, until that is true. Here, only calls with one argument match, so calls with options need a `find` of their own, without a `rewrite`. Run `codling standard move http-client --dry-run`, then without `--dry-run`, then read the diff and run the tests.

Move by hand only what differs from place to place, in small batches that each pass the tests, starting with the code that changes most, because it is copied most. `codling standard` shows how many places are left.

Finish it. When the old way is gone, delete its helpers, its dependency and any exceptions. If it cannot be finished now, say how many places are left.

## Changing direction

Treat a change of mind as normal. To choose another way, run `codling standard use` again. For a better way that is not there yet, put it in `use` and the old one in `ban`. The old choice becomes old code, and Codling counts down from there. Never add a second standard for the same job. To drop one, use `codling standard remove`.
