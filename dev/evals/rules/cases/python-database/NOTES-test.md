# python-database

What `#?` means here, and how the marks were decided.

- Marked: connecting, executing, committing. `#?`: cursors, fetching what was executed a line before, and closing. Building a query is fine.
- `#?`: making an engine, `session.add`, which waits for the commit, and beginning a transaction.
- Django queries are marked where they are run. A MongoDB cursor asks when it is looped over. DuckDB counts as a database.

## The same for all nine standards about places

- Imports are not marked. Importing something does not do it yet. The line that calls it is marked.
- Giving such a function another name, or having it as the default of a parameter, is `#?`: it does nothing itself but hands the ability on.
- Calling a function of ours that does it is not marked. The line inside is.
- An expression over several lines is marked where it begins. If only an argument inside it goes against the sentence, that line is marked. `#<` ends the line where an expression begins if the call that matters is further down.

## How they were made

The author read none of the rules, but the CLAUDE.md of the project was in the context. It names the rules behind the Rust standards, so the samples are not fully blind. Every file compiles with Python 3.14. APIs of packages were checked with pyright against the packages of December 2026.
