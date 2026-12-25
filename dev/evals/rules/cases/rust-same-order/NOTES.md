# rust-same-order

`//~` is on the line where the hash map (or hash set, which is the same thing underneath) is walked, if the order can be seen in what comes out: a list, a text, a message, the first match, or which item is removed. Walking one is fine when the order cannot matter: whole number sums, counts, `any`, `all`, `min`, `max`, changing every value, filling another map, or sorting everything afterwards. So a rule that forbids all walking finds too much here.

Hard ones:
- `dev/scoreboard.rs`: sorting only by score leaves ties in the order of the map, and `max_by_key` picks any of the best. Both `//~`.
- `dev/average.rs` and `test/theme.rs`: `{:?}` of a map, once inside a derived `Debug`, prints it in its own order.
- `test/game_world.rs`, `storm`: each unit gets the next roll, so the order decides who gets hurt.
- `test/theme.rs`: the mark is where the macro is used, since the same macro is fine for a list.
- `test/cleanup.rs`, `announce`: walked through a stored iterator. `all` alone would be fine, but it sends messages.

`//?`:
- `dev/average.rs`: adding fractions in another order changes the last digits. Most people would not care.
- `dev/translations.rs`, `test/survey.rs`: hands the map's own iterator to a caller. The caller that shows the order is marked.
