# python-catch-all

What `#?` means here, and how the marks were decided.

- Catches everything: bare, `Exception`, `BaseException`, or one of them in a tuple or behind another name. Fine if every way through raises, also something else with `from`.
- `#?`: `raise` in only some cases, `set_exception`, which passes it on in another way, and `suppress(Exception)`, which is no `except`.

## How they were made

The author read none of the rules, but the CLAUDE.md of the project was in the context. It names the rules behind the Rust standards, so the samples are not fully blind. Every file compiles with Python 3.14. APIs of packages were checked with pyright against the packages of December 2026.
