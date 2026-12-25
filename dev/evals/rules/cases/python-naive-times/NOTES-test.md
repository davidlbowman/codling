# python-naive-times

What `#?` means here, and how the marks were decided.

- Marked: the line that makes a time without a zone, also a constant or a default. Dates have no zone and are not times.
- `#?`: `to_datetime`, `parser.parse` and `parsedate_to_datetime`, which depend on the text, a naive time that `localize` gets on the next line, and `datetime.today` that is not called yet.
- `strftime(.., localtime())` in a file name is marked, because nobody can tell the zone later.

## How they were made

The author read none of the rules, but the CLAUDE.md of the project was in the context. It names the rules behind the Rust standards, so the samples are not fully blind. Every file compiles with Python 3.14. APIs of packages were checked with pyright against the packages of December 2026.
