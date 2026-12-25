# Notes for rust-unsafe

The author never opened the codling repo, but its CLAUDE.md was in the context and names the rule behind most standards (such as the clippy lints). Labels follow the sentence, but the samples are not fully blind.

A statement over several lines is marked where its expression starts, even if the tool points at the last call.

## Lines marked `//?`

- `unsafe extern`, `unsafe impl` and `unsafe fn` outside of home: the sentence says "blocks", but the second half promises more.

A SAFETY comment does not help outside of home. A block in a macro is marked in the macro.
