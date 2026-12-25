# rust-needless-work

`//~` is on the line that does the work: a value that is thrown away on some path, or a collection or text that is built only to be walked, counted or copied into another one once.

"Stored only to be read once" cannot mean every variable that is read once, since then nearly every `let` would be wrong. Only things that take memory of their own count.

Not marked: fallbacks that cost nothing (`unwrap_or(0)`, `Vec::new()`, `String::new()`, constants), and collections that are needed for sorting, joining, unique values, starting threads, or letting go of a borrow.

`//?`:
- `dev/permissions.rs`, `may_view`: builds a whole set for one lookup, but another function decides that.
- `dev/leaderboard.rs`, `top`: sorts everything to get the first one, but the caller also keeps the sorted list.
- `test/route_planner.rs`, `detour`: `length` is worked out even without a limit, but it is a small sum and the code reads well.
- `test/word_count.rs`, `longest`: the function it calls returns a list, so the caller has no choice.

`dev/leaderboard.rs`: the text is worked out where the macro is used, so the mark is there and not in the macro.
