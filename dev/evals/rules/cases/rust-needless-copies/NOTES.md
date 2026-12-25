# rust-needless-copies

`//~` is on a copy that can be left out by moving or borrowing, with at most a change to a private function that is in the same file. The mark is on the line that makes the copy.

Judgement calls:
- Only copying counts, not how it is written. `.cloned()` on `Duration` (`test/retry_policy.rs`) copies nothing that could be borrowed more cheaply, and `text.to_string()` on a `String` that has to be returned (`dev/undo_history.rs`) is a copy that is needed. Neither is marked. A rule that prefers `copied()` or `clone()` there checks style, and this sentence does not ask for it.
- `dev/shipping.rs`, `label_for(parcel.to.clone())`: the private function could borrow, so the copy at the call is marked.
- `dev/route_table.rs`: copying the `Rc` only to call it is cheap, but still not needed. The mark is on the use of the macro, not in the macro.
- `dev/user_import.rs`, `emails`: the user is owned and thrown away, so the field can be moved out.
- `dev/event_bus.rs`: the last listener could get the original, but nobody writes it like that, so it is not marked. The same goes for returning copies from getters: that is how the function was designed.
- `test/search_filter.rs`, `best`: `run` returns references into `texts`, so the copy could be avoided only by rewriting the function. Not marked.
