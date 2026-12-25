# rust-private-by-default

"Is used from outside" is read as "can be reached from outside", because one file cannot show who uses it. `//~` is on every bare `pub` that the outside cannot reach, at the line with the word `pub`. `pub(crate)`, `pub(super)` and `pub(in ...)` are fine: they say how far they go.

In a file that is not `// in public` nothing is taken to be exported again somewhere else.

Decided from the words of the sentence, though people may do it otherwise:
- Fields and methods that say `pub` in a type that the outside cannot reach are marked. Many people write `pub` there because the type already limits it. If that is allowed, drop these lines: `dev/slug.rs` `new`; `dev/tokenizer.rs` `new`; `dev/session.rs` `user` (twice); `test/geometry.rs` `Square(pub f64)`; `test/shared_prelude.rs` `cylinders`; `test/arena.rs` `first_unchecked`, `float`, `whole`; `test/feature_flags.rs` `is_on`.
- `pub use` that reaches no further than the crate is marked too (`test/shared_prelude.rs`, `test/feature_flags.rs`).

Not marked:
- `dev/plugin_abi.rs`: other programs call these functions by their exported name.
- `test/builder.rs`: `RequestBuilder` is in a private module, but a public function returns it, so its methods are used from outside.
- `test/timetable.rs`: `BadTime` cannot be named from outside, but it is returned, so it is used there.
- `dev/matrix.rs`, `test/shared_prelude.rs`: exported again with `pub use`, once through a glob.

`dev/counters.rs`: `pub` is written where the macro is used, so the mark is there.
