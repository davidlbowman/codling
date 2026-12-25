# rust-processes

What `//?` means here, and how the marks were decided.

- Marked: the line that starts it (`spawn`, `output`, `status`, `run`, `read`, `exec`), also when a library does it, such as `open::that`.
- `//?`: building a `Command` that is started on another line, and `fork`, which starts a copy and not another program.
- Not marked: waiting for or stopping a `Child` that was given, threads, `clap::Command`.

## The same for all eight standards about places

- `use` lines are not marked. Importing something does not do it yet. The line that calls it is marked.
- `pub use` of such a function is `//?`, because it does nothing itself but hands the ability on.
- Calls of a local function or macro that does it are not marked, or `//?` for macros. The line inside is marked.
- An expression over several lines is marked where it begins. If only a closure or argument inside it goes against the sentence, that line is marked.

Files that begin with `needs:` were compiled against the real crates in December 2026.
