# rust-random

`//~` is on every line that opens a source that is different each time (`rand::rng()`, `from_os_rng()`, `fastrand::Rng::new()`, `RandomState::new()`) and on every line that takes a value from such a source that the same file opened. A line that only imports something is not marked, since it makes nothing. A rule that reports imports will look wrong here, though it may be just as useful.

`//?`:
- A source with a fixed seed (`dev/quiz.rs` `daily`, `test/simulated_sensor.rs` `repeatable`): it makes "random" values, but the same ones every time, which is what the second half of the sentence wants.
- Values taken from a source that the caller passes in (`test/sampling.rs` `keep`, `test/simulated_sensor.rs` `read`): the function makes them, but the caller decides if they repeat.

Not marked: `Uuid::new_v5` and hashes with fixed keys (always the same), and a `HashMap`, which uses random keys inside but gives nobody a random value.

`dev/load_test.rs`: the macro names the crate itself, so the mark is in the macro. `test/file_names.rs`: the constant that names the function is marked, not the call through it.

Versions the samples were compiled with: rand 0.9, rand_distr 0.5, rand_chacha 0.9, fastrand 2, getrandom 0.3, uuid 1, nanoid 0.4. rand 0.10 has other names for some of this.
