# rust-printing

What `//?` means here, and how the marks were decided.

- Standard error counts as printing, and so do `dbg!`, clap's `print_help` and `libc::write` to 1 or 2.
- `//?`: logging with `log` or `tracing`, because it depends on the program whether that prints. Getting `stdout()` without writing, `flush`, colors.
- If `stdout()` is handed to something that takes any writer, the line that hands it over is marked.
- Not marked: `write!` to a `String`, a `Formatter` or `impl Write`.

## The same for all eight standards about places

- `use` lines are not marked. Importing something does not do it yet. The line that calls it is marked.
- `pub use` of such a function is `//?`, because it does nothing itself but hands the ability on.
- Calls of a local function or macro that does it are not marked, or `//?` for macros. The line inside is marked.
- An expression over several lines is marked where it begins. If only a closure or argument inside it goes against the sentence, that line is marked.

Files that begin with `needs:` were compiled against the real crates in December 2026.
