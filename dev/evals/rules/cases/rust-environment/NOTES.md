# rust-environment

What `//?` means here, and how the marks were decided.

- Marked: also what libraries do when asked to, such as `env` in clap, `envy`, `figment` and `libc::getenv`.
- `//?`: `env!` and `option_env!` read while compiling. `temp_dir()` reads TMPDIR without saying so. `dotenv()` changes variables from a file. A function that is named but not called yet.
- Not marked: arguments, `current_dir()`, constants, and variables given to another program with `Command::env`.

## The same for all eight standards about places

- `use` lines are not marked. Importing something does not do it yet. The line that calls it is marked.
- `pub use` of such a function is `//?`, because it does nothing itself but hands the ability on.
- Calls of a local function or macro that does it are not marked, or `//?` for macros. The line inside is marked.
- An expression over several lines is marked where it begins. If only a closure or argument inside it goes against the sentence, that line is marked.

Files that begin with `needs:` were compiled against the real crates in December 2026.
