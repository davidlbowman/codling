# python-untyped

What `#?` means here, and how the marks were decided.

- One mark for each function, at `def`. If a single parameter further down is the only one without a type, it has the mark and `def` ends with `#<`. Decorated functions have `#<` at the decorator.
- A default does not say a type. `self`, `cls` and lambdas need none. Private and nested functions count.
- `#?`: `dict` and `list` without what is in them, and `Any`.
- `*args` and `*_` without a type are marked.

## How they were made

The author read none of the rules, but the CLAUDE.md of the project was in the context. It names the rules behind the Rust standards, so the samples are not fully blind. Every file compiles with Python 3.14. APIs of packages were checked with pyright against the packages of December 2026.
