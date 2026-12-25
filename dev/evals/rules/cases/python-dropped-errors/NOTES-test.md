# python-dropped-errors

What `#?` means here, and how the marks were decided.

- Marked is the line of `except`, not the `pass` below it. A comment that says why, or a log, makes it fine.
- Returning `None` or a default without a word counts as dropping, also when a caller could guess it.
- `return` in `finally`, `__exit__` that returns true, a decorator with a default, and `future.exception() is None` are marked.
- `#?`: trying another import or another encoding, where the error is the answer to a question.

## How they were made

The author read none of the rules, but the CLAUDE.md of the project was in the context. It names the rules behind the Rust standards, so the samples are not fully blind. Every file compiles with Python 3.14. APIs of packages were checked with pyright against the packages of December 2026.
