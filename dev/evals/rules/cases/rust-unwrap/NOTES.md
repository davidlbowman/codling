# Notes for rust-unwrap

The author never opened the codling repo, but its CLAUDE.md was in the context and names the rule behind most standards (such as the clippy lints). Labels follow the sentence, but the samples are not fully blind.

A statement over several lines is marked where its expression starts, even if the tool points at the last call.

## Lines marked `//?`

- `Condvar::wait().unwrap()` and `Mutex::into_inner().unwrap()`: both only fail because of a poisoned lock, but neither takes one.
- `expect("failed")`: a message, but it does not say what was assumed.
- `unwrap()` in a const: fails while compiling, never while running.

`unreachable!()`, `panic!()` and `expect("")` without a message count as violations. `OnceLock` is not a lock here. Methods of one's own called `unwrap` or `expect` are fine. Indexing was not considered.
