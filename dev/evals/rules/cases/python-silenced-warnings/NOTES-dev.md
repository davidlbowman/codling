# python-silenced-warnings

What `#?` means here, and how the marks were decided.

- Two things are needed: what is silenced, and why. The reason may be behind the directive or in a comment right above it.
- `fmt: off` and `pragma: no cover` silence no warning.
- A bare `TODO`, or `does not work otherwise` without saying what is silenced, is not enough.

## How they were made

The author read none of the rules, but the CLAUDE.md of the project was in the context. It names the rules behind the Rust standards, so the samples are not fully blind. Every file compiles with Python 3.14. APIs of packages were checked with pyright against the packages of December 2026.
