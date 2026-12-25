# rust-database

What `//?` means here, and how the marks were decided.

- Marked: opening, preparing, running, beginning and committing. Embedded databases (sled, redb) count as databases.
- `//?`: getting columns out of a row, SQL text or queries that are built but not run, tables and models (`table!`, `FromRow`, `DeriveEntityModel`), pools that do not connect yet. They do not talk to the database, but a change to it does not stay in one place either.
- `//?`: Redis, which some call a cache and others a database. `last_insert_rowid()` only asks the open connection. Collecting rows from a lazy iterator.
- Types such as `&Connection` in signatures are not marked.

## The same for all eight standards about places

- `use` lines are not marked. Importing something does not do it yet. The line that calls it is marked.
- `pub use` of such a function is `//?`, because it does nothing itself but hands the ability on.
- Calls of a local function or macro that does it are not marked, or `//?` for macros. The line inside is marked.
- An expression over several lines is marked where it begins. If only a closure or argument inside it goes against the sentence, that line is marked.

Files that begin with `needs:` were compiled against the real crates in December 2026.
