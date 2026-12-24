# Working on Codling

Read `ARCHITECTURE.md` for where things are and the rules. `standard/codling.toml` has the rules for its structure, and `make check` fails when one is broken. Fix the structure, not the rule. Commit straight to `main`. There are no outside contributors.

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
- `evals/lab/run.sh` runs any command on a fresh copy of a repo with nobody there, such as `steer`. It keeps the output, the changes and the trace, and tries the new check on old code. The user wants you to use it to improve Codling without them. Use a few runs at a time, never a whole batch, and tell them how many you used.
- Read what the agent changed, not only its summary, and check its claims against the code.
- Only run them on throwaway clones, never on the user's own repos.

The scores are noisy. Five repos is few, and a difference of 1 or 2 points in skill means nothing.

## Two builds

- **Released:** `make release-build`. It has no telemetry in it, and the release workflow checks that.
- **Development:** `--features telemetry`, which `make fix` uses. Building the whole workspace turns this on too, so never hand someone a binary from `cargo build --workspace`.
