# Working on Codling

Read `docs/ARCHITECTURE.md` for where things are and the rules. `codling/` says how its code is organized, and `make check` fails when a change goes against that. Fix the code, not the standard. Commit straight to `main`. There are no outside contributors.

`docs/LEARNINGS.md` says what we tried and what came of it. Read it before proposing something, and add to it after every experiment, also when nothing came of it. `research/` has the open questions, what others measured, and how eval sets grow and shrink.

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

<!-- codling:standards. Change codling/ and run `codling standard sync`, not this -->
## Standards

`codling check` measures these. Follow them even where older code does not.

- **Changing one command never breaks another. What they share goes in agent, reports or creature.** In `crates/cli/src/commands`: do not use `crate::commands::*`. (`codling/commands-apart.toml`)
- **Code that commands share does not depend on any one of them.** In `crates/cli/src` except `crates/cli/src/main.rs`, `crates/cli/src/commands`: do not use `crate::commands`. (`codling/commands-last.toml`)
- **Core looks things up with the fastest hasher, because its keys come from the code it measures and not from strangers on a network.** In `crates/core/src`: use `rustc_hash::FxHashMap`, not `std::collections::HashMap` or `std::collections::HashMap::new` or `std::collections::HashSet` or `std::collections::HashSet::new`. (`codling/fast-hash-maps.toml`)
- **Adding a language means writing one file, not searching for every place that treats one differently. Only the creature may, for its colors.** In `crates/core/src`, `crates/cli/src` except `crates/core/src/languages`: do not use `codling_core::Language::*`. (`codling/languages.toml`)
- **Codling never crashes because nobody reads its output anymore, as in `codling | head`.** In `crates/cli/src`: use `crate::output`, not `std::println!` or `std::print!`. (`codling/printing.toml`)
- **The same commit always gives the same answer, and only the cli talks to people.** In `crates/core/src`: do not use `std::time::Instant` or `std::time::SystemTime` or `std::net` or `std::print!` or `std::println!` or `std::eprint!` or `std::eprintln!` or `std::dbg!`. (`codling/pure-core.toml`)
- **No error is thrown away without a word. Where one does not matter, the code says why.** Everywhere: `clippy::let_underscore_must_use` or `clippy::unused_result_ok` finds nothing. (`codling/rust-dropped-errors.toml`)
- **Every silenced warning and every unsafe block says why it is fine.** Everywhere: `clippy::allow_attributes_without_reason` or `clippy::undocumented_unsafe_blocks` finds nothing. (`codling/rust-explained-exceptions.toml`)
- **Nothing but dev/telemetry/src/export.rs calls other services, so timeouts, retries and errors are handled once.** Everywhere except `dev/telemetry/src/export.rs`: do not use `isahc::*` or `reqwest::*` or `surf::*` or `ureq::*`. (`codling/rust-http.toml`)
- **Nothing is copied that could be moved or borrowed.** Everywhere: `clippy::cloned_instead_of_copied` or `clippy::implicit_clone` or `clippy::inefficient_to_string` or `clippy::redundant_clone` finds nothing. (`codling/rust-needless-copies.toml`)
- **Nothing is worked out that may not be needed, or stored only to be read once.** Everywhere: `clippy::needless_collect` or `clippy::or_fun_call` finds nothing. (`codling/rust-needless-work.toml`)
- **What says pub is used from outside its crate, so everything else can change freely.** Everywhere: `rust::unreachable_pub` finds nothing. (`codling/rust-private-by-default.toml`)
- **Nothing but crates/core/src/git and crates/cli/src/agent starts other programs, so what they can do is decided once.** Everywhere except `crates/core/src/git`, `crates/cli/src/agent`: do not use `std::process::Command` or `tokio::process::Command`. (`codling/rust-processes.toml`)
- **Results never depend on the order of a hash map, which is different each time.** Everywhere: `clippy::iter_over_hash_type` finds nothing. (`codling/rust-same-order.toml`)
- **Shared data is behind one pointer and one kind of lock, not two.** Everywhere: `clippy::rc_buffer` or `clippy::rc_mutex` finds nothing. (`codling/rust-shared-data.toml`)
- **A silenced warning comes back when there is no reason for it anymore, because it uses expect.** Everywhere: do not use `allow`. (`codling/rust-silenced-warnings.toml`)
- **An error is a type and not just text, so callers can add to it and tell it apart.** Everywhere: do not use `result-with-string`. (`codling/rust-string-errors.toml`)
- **What is on the main branch is finished.** Everywhere: do not use `std::dbg!` or `std::todo!` or `std::unimplemented!`. (`codling/rust-unfinished.toml`)
- **When something that cannot happen does, the message says what was assumed. Only locks are left out.** Everywhere: do not use `unwrap`. (`codling/rust-unwrap.toml`)
- **Everything in crates/ ships, and nothing in dev/ does.** Everywhere: `dev/ships.sh` has to pass. (`codling/shipped-code.toml`)
<!-- /codling:standards -->
