# python-naive-times

What `#?` means here, and how the marks were decided.

- Marked: the line that makes a time without a zone, also a constant or a default. Dates have no zone and are not times.
- `#?`: `date.today()`, which silently uses the local zone. `fromisoformat` of an unknown text. `now(zone)` where zone may be None.
- `strptime(..).replace(tzinfo=..)` in one expression is fine. Taking the zone away for a database is marked.

## How they were made

The author read none of the rules, but the CLAUDE.md of the project was in the context. It names the rules behind the Rust standards, so the samples are not fully blind. Every file compiles with Python 3.14. APIs of packages were checked with pyright against the packages of December 2026.
