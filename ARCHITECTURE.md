# How Codling is organized

You need Rust and git. The toolchain version is in `rust-toolchain.toml`.

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run --release -p codling -- check    # what your change does to our own debt
```

## Where things are

| Path | What it does |
| --- | --- |
| `crates/core` | The analysis. No terminal output and no creature |
| `crates/pet` | The creature: its story, art and rendering. Only reads what core finds |
| `crates/cli` | The `codling` command, with one module for each subcommand |
| `crates/testing` | Throwaway repos for tests |
| `evals/ranking` | Checks the ranking against later bug fixes |
| `evals/agent` | Checks whether work orders help a coding agent. Costs money to run |
| `bin`, `package.json` | The npm package, which starts the right binary |
| `action.yml` | The GitHub Action |

Inside `crates/core/src`, data flows one way:

1. `source` measures one file: functions, imports and words.
2. `scan` measures every file on disk or in a commit.
3. `debt` finds the four kinds of debt and adds them up.
4. `work_orders` ranks debt and says how to fix it, using `git` history.
5. `standard` checks the rules a team chose. It has no effect on debt.
6. `timeline` and `compare` look at debt over time and between versions.

## Rules

- **Same commit, same answer.** No clock, network or randomness, and no model that scores code. Use whole numbers for anything that is compared.
- **Being quiet beats being wrong.** Leave out a finding when it might be false.
- **Test ideas on real repos.** Before and after changing `work_orders/rank.rs`, run `codling-eval`.
- **Raise the version when results change:** `SCHEMA_VERSION` for JSON output, and the `CACHE_VERSION` next to each cache.

## Adding a rule or adapter

Built-in adapters are in `crates/core/src/standard/adapters`, in the same format people write. Add new ones to `BUILT_IN` in `adapter.rs`, and cover each rule in `crates/core/tests/standard.rs`. Leave out what common linters already do well.

## Adding a language

Add it to `crates/core/src/source/language.rs`, which says what counts as a function, a decision and nesting. Then teach `reach.rs` which functions are private, and `imports.rs` how imports look if files can import each other. Add a case to `crates/core/tests/measure.rs`.
