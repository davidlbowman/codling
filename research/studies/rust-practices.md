# What respected Rust codebases enforce, and we do not offer yet

From the settings, scripts and written rules of 39 codebases, on 2026-12-24. The number is how many enforce it, at least in part.

| Practice | How many | What it would take |
| --- | --- | --- |
| Everything public is documented, `rust::missing_docs` | 26 | For libraries, not for every app |
| Public types can be printed, `rust::missing_debug_implementations` | 11 | The same |
| No dependency accepts any version | 7 | A `check` with cargo-deny |
| Dependencies only come from approved places | 6 | A `check` with cargo-deny |
| Links in the docs work | 6 | Needs rustdoc |
| A fast hasher unless strangers choose the keys | 5 | Adding a package. The only one here with a measured effect |
| Copying a shared pointer looks different from copying data | 4 | One line, but others call it noise |
| Asking whether a path exists counts as touching the disk | 3 | Codling cannot follow methods yet |
| Crates only depend on each other in the agreed direction | 3 | A new kind of standard |
| Every declared dependency is used | 3 | A lint with false alarms |
| Tasks start in one place, so they can be cancelled | 2 | A standard with a home |

**They disagree** about `mod.rs` (4 require it, 1 forbids it), `Arc::clone(&x)`, duplicate dependencies, whose locks to use, and loops or iterators. Those can be rivals to test, not defaults.
