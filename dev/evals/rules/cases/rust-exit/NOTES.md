# rust-exit

What `//?` means here, and how the marks were decided.

- Marked: `exit` and `abort` of all kinds, clap's `Error::exit`, and signals sent to oneself.
- `//?`: `panic!` and `expect` end a thread, and only sometimes the program. `Parser::parse()` ends it when arguments are wrong. `exec()` replaces it with another.
- Not marked: returning an `ExitCode` from `main`, stopping a task or another process.

## The same for all eight standards about places

- `use` lines are not marked. Importing something does not do it yet. The line that calls it is marked.
- `pub use` of such a function is `//?`, because it does nothing itself but hands the ability on.
- Calls of a local function or macro that does it are not marked, or `//?` for macros. The line inside is marked.
- An expression over several lines is marked where it begins. If only a closure or argument inside it goes against the sentence, that line is marked.

Files that begin with `needs:` were compiled against the real crates in December 2026.
