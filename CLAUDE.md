# Working on Codling

Read `docs/ARCHITECTURE.md` for where things are and the rules. `standards/` says how its code is organized, and `make check` fails when a change goes against that. Fix the code, not the standard. Commit straight to `main`. There are no outside contributors.

## Improving it

Do not guess. Every change that could affect results or speed goes through this loop:

1. `make up`, then `make scores` to see where things stand.
2. Change one thing.
3. `make check`.
4. `make eval`. It is free and takes about a minute. Use `CODLING_EXPERIMENT=name make eval` before committing, to tell attempts apart.
5. `make scores`. Keep the change only if it is better than the last version, or as good and simpler.
6. Commit, then `make eval` once more, so the score belongs to a clean commit.

For anything about `codling fix`:

- `make fix REPO=...` runs a real agent and records every step. `make trace` shows where the time went.
- `make eval-agent TASKS=... RESULTS=...` compares work orders with no work orders. Both use up the user's Claude subscription, and there is no API key. Say how many runs you need and ask first. Dollar figures are only what the same work would cost at API prices, so use them to compare runs and never call them a cost.
- `dev/evals/lab/run.sh` runs any command on a fresh copy of a repo with nobody there, such as `steer`. It keeps the output, the changes and the trace, and tries the new check on old code. The user wants you to use it to improve Codling without them. Use a few runs at a time, never a whole batch, and tell them how many you used.
- Read what the agent changed, not only its summary, and check its claims against the code.
- Only run them on throwaway clones, never on the user's own repos.

The scores are noisy. Five repos is few, and a difference of 1 or 2 points in skill means nothing.

## Two builds

- **Released:** `make release-build`. It has no telemetry in it, and the release workflow checks that.
- **Development:** `--features telemetry`, which `make fix` uses. Never hand someone that one.

<!-- codling:standards. Change standards/ and run `codling standard sync`, not this -->
## Standards

Do each of these one way, even where older code does not.

- **Depending on commands:** Let only `main.rs` use `commands`. Not a `use` of `crate::commands` anywhere else. Code that commands share cannot depend on one of them.
- **Treating one language differently:** Add a question to `Rules` in `crates/core/src/languages/rules.rs`, and answer it in each language's file. Not naming a `Language` anywhere else. Adding a language should not mean searching for every place that treats one differently.
- **Keeping core deterministic:** Core never reads the time, uses randomness or the network, or prints. The same commit has to give the same answer, and only the cli talks to people.
- **Sharing code between commands:** Put it in `agent`, `reports` or `creature`, below the commands. Not a `use` of another command. When commands use each other, changing one can break another.
- **Separating what ships from what does not:** Code in a release goes in `crates/`. Tools for working on Codling go in `dev/`, and `crates/` only uses them in tests or behind the `telemetry` feature. Anyone can see what a release contains by looking at the top directories.
<!-- /codling:standards -->
