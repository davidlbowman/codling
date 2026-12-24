# Races so far

Each one is Codling against Codling with a single change, run with `race.py`. Numbers are medians. Only what is better somewhere and worse nowhere is kept.

| Date | Change | Seen in | Result | Kept |
| --- | --- | --- | --- | --- |
| 2026-12-24 | None, to check the race itself | | Nobody can tell, on 6 numbers | |
| 2026-12-24 | A loop that wastes time, to check the race itself | | 18% to 21% more time | |
| 2026-12-24 | `FxHashMap` instead of the standard one, in core | cargo, oxc, polars, rolldown, rust-analyzer | 14% less CPU for `onboard` on nushell. Nobody can tell on tokio | Yes, `codling/fast-hash-maps.toml` |
| 2026-12-24 | mimalloc as the allocator | jj, zed and others | 10% to 12% less time for `debt` and `next`, but 2.3 to 2.8 times the memory | No |
| 2026-12-24 | `lto = "fat"` and `panic = "abort"` | oxc, swc, uv | Nobody can tell, on 9 numbers | No |

These are about one codebase, so they are no advice for others yet.
