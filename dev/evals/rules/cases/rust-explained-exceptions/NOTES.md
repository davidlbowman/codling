# Notes for rust-explained-exceptions

The author never opened the codling repo, but its CLAUDE.md was in the context and names the rule behind most standards (such as the clippy lints). Labels follow the sentence, but the samples are not fully blind.

A statement over several lines is marked where its expression starts, even if the tool points at the last call.

## Lines marked `//?`

- `#[unsafe(no_mangle)]`: unsafe, but not a block.
- `needless_range_loop` in tile_map.rs: the comment above gives a reason for the loop, not clearly for the silenced warning.

A normal comment that gives the reason counts as an explanation, for `allow` and for unsafe, without the word SAFETY. A comment that only says what the code does (bitmap_blend.rs) does not.
`expect` without a reason counts as a violation, because it silences a warning too.
