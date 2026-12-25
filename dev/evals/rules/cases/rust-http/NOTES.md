# rust-http

What `//?` means here, and how the marks were decided.

- The sentence says services, not HTTP. So TCP, UDP, SMTP, WebSockets, S3 and gRPC to others are marked.
- Marked: the line that sends or connects. `//?`: making clients, building requests, and using a connection that the same function opened.
- Not marked: servers that others call, and types such as `Url` and `StatusCode`.

## The same for all eight standards about places

- `use` lines are not marked. Importing something does not do it yet. The line that calls it is marked.
- `pub use` of such a function is `//?`, because it does nothing itself but hands the ability on.
- Calls of a local function or macro that does it are not marked, or `//?` for macros. The line inside is marked.
- An expression over several lines is marked where it begins. If only a closure or argument inside it goes against the sentence, that line is marked.

Files that begin with `needs:` were compiled against the real crates in December 2026.
