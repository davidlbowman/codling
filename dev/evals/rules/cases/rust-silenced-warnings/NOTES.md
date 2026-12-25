# Notes for rust-silenced-warnings

The author never opened the codling repo, but its CLAUDE.md was in the context and names the rule behind most standards (such as the clippy lints). Labels follow the sentence, but the samples are not fully blind.

A statement over several lines is marked where its expression starts, even if the tool points at the last call.

## Lines marked `//?`

- `allow` in a macro (game_entities.rs): `expect` could fail for one use of the macro and not for another.
- `allow(unused_mut)` in platform_paths.rs: needed on some platforms only, so a plain `expect` would warn on the others.

An `allow` with a reason is still a violation, as the sentence is about coming back. `cfg_attr(.., allow(..))` is one too.
