# Notes for rust-dropped-errors

The author never opened the codling repo, but its CLAUDE.md was in the context and names the rule behind most standards (such as the clippy lints). Labels follow the sentence, but the samples are not fully blind.

A statement over several lines is marked where its expression starts, even if the tool points at the last call.

## Lines marked `//?`

- `parse().unwrap_or(50)`: a default for bad input is normal to many, but the user is never told that it was bad.
- `try_recv().is_err()`: the error is read as a signal, but "empty" and "disconnected" become the same.
- `let _ = write!(string, ..)`: writing to a String cannot fail, so no error is lost. Still, no word about it.
- Calls of a macro that drops the error: the macro itself is marked.

Counted as violations: `if let Ok` without else, `let Ok .. else { continue }`, `Err(_) => false`, `map_while(Result::ok)`, `unwrap_or_default()` on a read.
