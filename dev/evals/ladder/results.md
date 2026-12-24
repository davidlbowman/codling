# Races so far

Each one is Codling against Codling with a single change, run with `race.py`. Numbers are medians. Only what is better somewhere and worse nowhere is kept.

| Date | Change | Seen in | Result | Kept |
| --- | --- | --- | --- | --- |
| 2026-12-24 | None, to check the race itself | | Nobody can tell, on 6 numbers | |
| 2026-12-24 | A loop that wastes time, to check the race itself | | 18% to 21% more time | |
| 2026-12-24 | `FxHashMap` instead of the standard one, in core | cargo, oxc, polars, rolldown, rust-analyzer | 14% less CPU for `onboard` on nushell. Nobody can tell on tokio | Yes, `codling/fast-hash-maps.toml` |
| 2026-12-24 | mimalloc as the allocator | jj, zed and others | 10% to 12% less time for `debt` and `next`, but 2.3 to 2.8 times the memory | No |
| 2026-12-24 | `lto = "fat"` and `panic = "abort"` | oxc, swc, uv | Nobody can tell, on 9 numbers | No |
| 2026-12-24 | `or_else`, `flat_map` and the like instead of needless work, in 4 files | biome, datafusion, firecracker, jj, nearcore, nushell, oxc, rustls, turso | Nobody can tell, on 6 numbers | Yes, because it is as good and clippy holds it. It is not a way to get faster |
| 2026-12-24 | `ahash` instead of `rustc-hash`, `rivals/ahash-maps.toml` | 4 of 39 codebases | Nobody can tell, on 6 numbers. The binary is as big | No |
| 2026-12-24 | `foldhash` instead of `rustc-hash`, `rivals/foldhash-maps.toml` | 5 of 39 codebases | Nobody can tell, on 6 numbers. The binary is as big | No |
| 2026-12-24 | Remember what each name in a file means, and never ask tree-sitter for a parent, which searches from the top of the tree | Our own timers | 35% less CPU, 24% less time and 5% less memory for `standard` on nushell | Yes |

What this says so far: leaving the standard hasher helped, and which fast one replaces it does not matter. Finding out where the time goes helped more than any practice we copied.

These are about one codebase, so they are no advice for others yet.
