# rust-shared-data

`//~` is on every line that writes a type with two pointers around the same data (`Arc<Vec<T>>`, `Arc<String>`, `Arc<Box<T>>`, `Arc<Arc<T>>`) or two locks (`Mutex<RwLock<T>>`, `Mutex<RefCell<T>>`), or that builds one whose type is not written anywhere else. A line that only builds, returns or opens a value of a type that is already marked is `//?`: it is the same problem, seen twice. An alias is marked where it is defined, not where it is used.

`Arc<Vec<T>>` is read as two pointers because `Arc<[T]>` does the same with one. `Arc<Mutex<Vec<T>>>` and `Arc<HashMap<..>>` are fine: something that grows needs its own memory.

Other `//?`:
- `dev/live_config.rs`: `Arc<RwLock<Arc<Config>>>` is two pointers, but on purpose: readers keep the old version while a new one is put in place.
- `dev/chart_data.rs`: `Rc<Mutex<T>>` is one pointer and one lock, so the words of the sentence allow it. It is the wrong lock, since an `Rc` never leaves its thread.

Not marked: different locks for different data in one struct (`dev/crawler.rs`), `RefCell` and `Rc` inside a list of children (`dev/scene.rs`), and `Arc<[Arc<str>]>`, where each pointer shares something else. In `test/syntax_tree.rs` it is the `Rc<Vec<..>>` around the names that counts, not the `Rc<str>` in it.
