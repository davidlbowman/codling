# Notes for rust-string-errors

The author never opened the codling repo, but its CLAUDE.md was in the context and names the rule behind most standards (such as the clippy lints). Labels follow the sentence, but the samples are not fully blind.

A statement over several lines is marked where its expression starts, even if the tool points at the last call.

## Lines marked `//?`

- Lines that make the text (`Err(format!(..))`, `map_err(|e| e.to_string())`): the decision is in the type, which is marked.
- Uses of an alias or of `Self::Err`: the line that sets it to text is marked.
- `anyhow::Result` and `bail!`: a type that callers can add to, but hard to tell apart.
- `(usize, String)` as error: more than text, but only just.

`&'static str`, `Box<str>` and `Cow<str>` count as text. Text inside an error type of its own does not.
