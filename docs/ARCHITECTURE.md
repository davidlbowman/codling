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

`dev/compose.yaml` runs Grafana, Loki and Tempo on this computer, and a container with everything needed to build Codling. Evals and `make fix` send scores and traces there, and `dev/evals/scores.py` shows them as text. The scores are kept in a Docker volume.

None of this is in a release. `codling` only sends anything when it is built with its `telemetry` feature, and even then only to the address in `CODLING_OTLP_ENDPOINT`.

CI checks every push to `main`. Releases are separate. For a version tag, `release.yml` builds each program once and publishes the same ones as a GitHub release and on npm. Run it by hand for a rehearsal that publishes nothing.

## Where things are

Everything in `crates/` ships. Nothing else does, and `make lint` checks that.

| Path | What it does |
| --- | --- |
| `crates/core` | The analysis. No terminal output and no creature |
| `crates/pet` | The creature: its story, art and rendering. Only reads what core finds |
| `crates/cli` | The `codling` command, with one module for each subcommand |
| `crates/cli/skills` | The skill that `codling skill` adds to a repo |
| `packaging/npm` | The npm package, which starts the right binary |
| `action.yml` | The GitHub Action. GitHub needs it at the root |
| `codling` | Our standards: what this repo does one way |
| `research` | Open questions, and what others measured |
| `dev/evals/rules` | Scores each rule of the library on labeled code. Free, takes seconds |
| `dev/evals/experiments` | Gives agents the same tasks in versions of any codebase. Uses your Claude subscription |
| `dev/telemetry` | Scores and traces for development |
| `dev/testing` | Throwaway repos for tests |
| `dev/evals/ranking` | Checks the ranking against later bug fixes |
| `dev/evals/agent` | Checks whether work orders help a coding agent. Uses your Claude subscription |
| `dev/evals/premise` | Tests whether agents do better in code that does one job one way. Uses your Claude subscription |
| `dev/evals/lab` | Runs any command with a real agent on a fresh copy of a repo |
| `dev/evals/ladder` | Races this version of a codebase against one with a single change, and says which is faster and smaller, or that nobody can tell. `make race` runs one, also between two standards for the same job, where the codemod makes the change. `rivals/` has standards that were tried and are not used, and `results.md` has every race |
| `dev/compose.yaml`, `Makefile` | The development platform |

Inside `crates/core/src`, data flows one way:

1. `languages` knows everything that is different between languages, with one file for each. Nothing else names one.
2. `source` measures one file: functions, imports and words.
3. `scan` measures every file on disk or in a commit.
4. `debt` finds the four kinds of debt and adds them up.
5. `work_orders` ranks debt and says how to fix it, using `git` history.
6. `standards` finds what a team banned, and moves it where it can. It has no effect on debt. `names.rs` finds out what a name refers to, and refuses to guess. `search_path.rs` finds the file that an import means in languages that search directories. `onboard.rs` finds out which standards of the library fit.
7. `timeline` and `compare` look at debt over time and between versions.

Inside `crates/cli/src`, commands sit on top and never use each other. What they share is below them:

- `reports` works out what `check`, `next` and `standard` say, for people, agents and MCP.
- `agent/lints.rs` runs clippy for standards that ban lints. To count or fix them in another version, it checks that out inside `.git`, so nobody's files change.
- `agent` sends a coding agent, runs the tests, judges the work, tells agents about the standards, and moves old code that does not need an agent. There is one judge for every command.
- `creature` draws what several commands show.

`codling/` has rules like these, and `codling standard` shows them. `make check` and CI fail when a change goes against one, or adds debt.

## Rules

- **[PHILOSOPHY.md](PHILOSOPHY.md) decides what counts as debt.** Its beliefs say what evidence they have, so keep that current.
- **Same commit, same answer.** Core has no clock, network or randomness, and no model that scores code. Use whole numbers for anything that is compared.
- **Agents change code, and Codling measures it.** Nothing an agent says has an effect on what counts.
- **A standard is exact or it is refused.** Before changing how names are followed, ban the same names with clippy and compare every line.
- **Being quiet beats being wrong.** Leave out a finding when it might be false.
- **Test ideas on real repos.** Before and after changing `work_orders/rank.rs`, run `make eval`.
- **Raise the version when results change:** `SCHEMA_VERSION` for JSON output, and the `CACHE_VERSION` next to each cache.

## Adding a standard to the library

The library is in `crates/core/src/standards/library`, in the same format people write. List new ones in `library.rs`, and cover each in `crates/core/tests/standards.rs`. Every one needs an opinion that most codebases should share, and an `intent` that is true once nothing is banned anymore. A linter may check the same thing, because linters cannot let old code stay while they stop new code. Say in a comment which respected codebases enforce it. Try each on real repos first, and read what it finds.

`<home>` stands for the one place that may do a job. Onboarding fills it in, and its `intent` has to be true for any home. The name of a standard starts with a group, which the languages list in `library`.

## Adding a language

Write its file in `crates/core/src/languages`, and list it in `languages/mod.rs`. `Rules` has no defaults, so the compiler asks for everything Codling has to know. If most of it is another language, as Rattle is Rust, start from that one's rules and change what is different, as `rattle.rs` does. A new way to name imports also needs `debt/modules.rs`. `names` can be `None` until the language can follow names exactly. Its `Layout` says if files are found through the name of their package, as in Rust, or by searching directories, as in Python. Add its grammar to `Cargo.toml` and a case to `crates/core/tests/measure.rs`.
