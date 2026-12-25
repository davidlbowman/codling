# Brief for writing labeled code

A tool enforces standards for code. Each standard is one sentence that people agree on. You write code samples and mark every line that goes against the sentence. We then measure whether the tool's rule finds exactly those lines.

**Never look at the rules themselves**: do not read anything in `crates/` or run `codling`. You are only told the sentences. Label what the SENTENCE means to an experienced reader, not what you guess a tool can find. If a rule turns out to be too narrow or too wide, that is what we want to learn.

## What to write

`cases/STANDARD/SPLIT/NAME.rs` (or `.ts`, `.tsx`), SPLIT is `dev` or `test`. For each standard at least 8 files in `dev` and 8 in `test`, 15 to 60 lines each. It must read like real application code from different people and domains, not like examples from documentation.

- End every line that goes against the sentence with `//~`. For code over several lines, mark the line where it starts. In TSX, where a comment cannot end the line, put `{/*~*/}` there.
- When a problem starts on an earlier line, such as where a lock is taken that is held too long, that line ends with `//<`.
- A line that reasonable people would argue about ends with `//?`. It counts neither way. Say why in `NOTES.md` of that standard.
- About a third of the files hold no violation but look suspicious: same words in comments, strings or names of their own, similar functions of other libraries, allowed variants.
- About a third are hard to find: renamed imports, re-exports, nested modules, macros, glob imports, generics, method calls, closures, async code, builder chains, type aliases.
- `test` uses other forms and other libraries than `dev`, so that improving on `dev` does not just repeat `test`.
- Code in tests (`#[cfg(test)]`, `*.test.ts`) never counts as going against a standard. Include some.
- Where the sentence allows one place, that place is `src/home/`. A file whose first line is `// in home` is put there. Everything else is outside.
- Rust files must compile by themselves with only the standard library, edition 2024, Rust 1.99.1 (check with `rustc +1.99.1 --edition 2024 --crate-type lib --emit=metadata`). If a sample is about another crate, begin with `// needs: tokio, rusqlite`, and take care that the API is real. TypeScript needs no packages.
- The marks must not change what the code means. No other comments about the standard, and nothing that gives away the answer.

Work only in your directory, start no other agents, publish nothing. When done, read every file once more as a skeptic and fix wrong marks.

Report in at most 200 words: how many files and marked lines for each standard, which sentences are unclear or impossible to label fairly and how you would word them better.
