# python-error-cause

What `#?` means here, and how the marks were decided.

- Python always shows the error that was being handled, but the sentence asks for `from`. `from None` says that it does not matter.
- `#?`: only the text of the first error is in the message, which says which one but loses the rest.
- `#?`: a helper that raises, called in `except`, and raising one error out of a group.
- Raising in `__exit__` because of the error it got is marked.

## How they were made

The author read none of the rules, but the CLAUDE.md of the project was in the context. It names the rules behind the Rust standards, so the samples are not fully blind. Every file compiles with Python 3.14. APIs of packages were checked with pyright against the packages of December 2026.
