# rust-files

What `//?` means here, and how the marks were decided.

- Marked: opening, reading, writing, renaming, copying and removing files, and input or output on a `File` that came from elsewhere.
- `//?`: input or output on a file that the same function opened, because that line is marked already. `seek`.
- `//?`: folders, links and questions such as `exists()` and `metadata()`. They need a disk, but read or write no file.
- Not marked: `impl Read` and `impl Write`, and working with paths.

## The same for all eight standards about places

- `use` lines are not marked. Importing something does not do it yet. The line that calls it is marked.
- `pub use` of such a function is `//?`, because it does nothing itself but hands the ability on.
- Calls of a local function or macro that does it are not marked, or `//?` for macros. The line inside is marked.
- An expression over several lines is marked where it begins. If only a closure or argument inside it goes against the sentence, that line is marked.

Files that begin with `needs:` were compiled against the real crates in December 2026.
