# How Codling is organized

You need Docker and make. `make help` lists everything.

```sh
make check    # lint and test, in a container
make up       # start the platform that keeps scores and traces
make eval     # score this version on real repos
make scores   # compare it with earlier versions
```

Without Docker, install Rust and use `make check RUN=`.

## The platform

`compose.yaml` runs Grafana, Loki and Tempo on this computer, and a container with everything needed to build Codling. Evals and `make fix` send scores and traces there, and `evals/scores.py` shows them as text. The scores are kept in a Docker volume.

None of this is in a release. `crates/telemetry` does nothing unless it is built with its `export` feature, and even then only sends to the address in `CODLING_OTLP_ENDPOINT`.

CI checks every push to `main`. Releases are separate: `release.yml` only runs for a version tag, or by hand as a rehearsal that publishes nothing.

## Where things are

| Path | What it does |
| --- | --- |
| `crates/core` | The analysis. No terminal output and no creature |
| `crates/pet` | The creature: its story, art and rendering. Only reads what core finds |
| `crates/cli` | The `codling` command, with one module for each subcommand |
| `crates/telemetry` | Scores and traces for development. Left out of releases |
| `crates/testing` | Throwaway repos for tests |
| `skills` | The skill that `codling skill` adds to a repo |
| `evals/ranking` | Checks the ranking against later bug fixes |
| `evals/agent` | Checks whether work orders help a coding agent. Uses your Claude subscription |
| `evals/lab` | Runs any command with a real agent on a fresh copy of a repo |
| `compose.yaml`, `deploy`, `Makefile` | The development platform |
| `bin`, `package.json` | The npm package, which starts the right binary |
| `action.yml` | The GitHub Action |

Inside `crates/core/src`, data flows one way:

1. `languages` knows everything that is different between languages, with one file for each. Nothing else names one.
2. `source` measures one file: functions, imports and words.
3. `scan` measures every file on disk or in a commit.
4. `debt` finds the four kinds of debt and adds them up.
5. `work_orders` ranks debt and says how to fix it, using `git` history.
6. `standards` counts how each job is done, and what goes against what a team chose. It has no effect on debt.
7. `timeline` and `compare` look at debt over time and between versions.

Inside `crates/cli/src`, commands sit on top and never use each other. What they share is below them:

- `reports` works out what `check`, `next` and `standard` say, for people, agents and MCP.
- `agent` sends a coding agent, runs the tests, judges the work, tells agents about the standards, and moves old code that does not need an agent. There is one judge for every command.
- `creature` draws what several commands show.

`standards/` has these as files, and `codling standard` shows them. `make check` and CI fail when a change goes against one, or adds debt.

## Rules

- **[PHILOSOPHY.md](PHILOSOPHY.md) decides what counts as debt.** Its beliefs say what evidence they have, so keep that current.
- **Same commit, same answer.** Core has no clock, network or randomness, and no model that scores code. Use whole numbers for anything that is compared.
- **Being quiet beats being wrong.** Leave out a finding when it might be false.
- **Test ideas on real repos.** Before and after changing `work_orders/rank.rs`, run `make eval`.
- **Raise the version when results change:** `SCHEMA_VERSION` for JSON output, and the `CACHE_VERSION` next to each cache.

## Adding a standard to the library

The library is in `crates/core/src/standards/library`, in the same format people write. List new ones in `library.rs`, and cover each in `crates/core/tests/standards.rs`. Keep it small, and leave out what common linters already do well.

## Adding a language

Write its file in `crates/core/src/languages`, and list it in `languages/mod.rs`. `Rules` has no defaults, so the compiler asks for everything Codling has to know. If most of it is another language, as Rattle is Rust, start from that one's rules and change what is different, as `rattle.rs` does. A new way to name imports also needs `debt/modules.rs`. Add its grammar to `Cargo.toml` and a case to `crates/core/tests/measure.rs`.
