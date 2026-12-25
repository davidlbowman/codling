# Notes for rust-unfinished

The author never opened the codling repo, but its CLAUDE.md was in the context and names the rule behind most standards (such as the clippy lints). Labels follow the sentence, but the samples are not fully blind.

A statement over several lines is marked where its expression starts, even if the tool points at the last call.

## Lines marked `//?`

- TODO and HACK comments beside code that works, and code that is commented out: many teams accept them on main.
- Imports of `dbg` and `todo` under another name: only the use is unfinished.
- Calls of a macro that contains `todo!`: the macro itself is marked.
- The line of code under a comment that admits it is a stub. The comment is marked, because the stub starts there.
- The match arm around the `todo!` in sync_client.rs.

Stubs that only a comment or a message gives away, and left over debug prints, count as violations.
