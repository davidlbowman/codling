# rust-clock

What `//?` means here, and how the marks were decided.

- `elapsed()` reads the clock, so it is marked. `duration_since`, `checked_add` and types such as `Instant` in signatures are fine.
- `//?`: `timeout` and `wait_timeout_while` wait for something else with a limit, which is not quite sleeping. Making an `interval` starts a timer, waiting for its `tick()` is what sleeps.
- `//?`: calls of the macro `step!`, whose body is marked.

## The same for all eight standards about places

- `use` lines are not marked. Importing something does not do it yet. The line that calls it is marked.
- `pub use` of such a function is `//?`, because it does nothing itself but hands the ability on.
- Calls of a local function or macro that does it are not marked, or `//?` for macros. The line inside is marked.
- An expression over several lines is marked where it begins. If only a closure or argument inside it goes against the sentence, that line is marked.

Files that begin with `needs:` were compiled against the real crates in December 2026.
