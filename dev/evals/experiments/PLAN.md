# The second batch, planned before it ran

Written on 2026-12-24, after 12 runs and before any of these.

**What the first 12 runs suggested:** agents finish the work in `mixed` too, but a change to the whole job costs about 2.2 times as much there. Adding a feature costs the same.

## `rust-git`, 144 runs

Three tasks, 8 times, with Sonnet 5.6 and Haiku 5.5, in three versions: `one-way`, `mixed`, and `told`, which is `mixed` with a `CLAUDE.md` that says where git belongs.

The measure is what a run would cost at API prices, because it weighs every kind of token. It is not money that anybody pays. Time is only shown, since many runs share one computer.

| Question | Yes, if | Otherwise |
| --- | --- | --- |
| Does one way make changes to the whole job cheaper? | The median price in `mixed` is at least 1.5 times that in `one-way`, for `locks` and for `log`, and a permutation test over both gives less than 0.01 | Not shown |
| Does one way make agents succeed more often? | `mixed` passes less often over all tasks, Fisher's exact test below 0.05 | Not shown |
| Does it help to add a feature? | The same two tests, for `dirty` | Not shown |
| Is telling enough, without moving old code? | `told` adds fewer new places than `mixed` in `dirty`, or is at least 1.5 times cheaper than `mixed` in the others | Moving old code is what counts |

Each model is judged by itself. Runs that did not finish are reported and count as not passed. Nothing gets another try, and there is no third batch for a result that we do not like.
