# What we learned

Newest first in each part. Every entry says how we know, so that a guess never turns into a fact. Beliefs that nobody tested are in [the philosophy](PHILOSOPHY.md), and open questions in [the research](../research/README.md).

- **Measured:** an experiment that can be run again says so.
- **Seen:** it happened, once or a few times.
- **Guess:** it makes sense, and nobody checked.

## Standards

| What | How we know | Date |
| --- | --- | --- |
| No standard here is proven to help an agent. One is proven to make Codling faster, `fast-hash-maps`. All others are opinions until they are tested | Measured, by what is missing | 2026-12-24 |
| That good engineers do something is a reason to test it, not proof. Of 5 practices we raced for speed or memory, 1 won, 3 made no difference and 1 used over twice the memory | [Measured](../dev/evals/ladder/results.md), on Codling only | 2026-12-24 |
| Finding out where the time goes helped more than any practice we copied: 35% less CPU against 14% | [Measured](../dev/evals/ladder/results.md), on Codling only | 2026-12-24 |
| Respected Rust codebases mostly enforce lints of clippy that prevent mistakes, and few rules of their own. So Codling runs clippy instead of doing it again | Seen, in the settings of 39 codebases | 2026-12-24 |
| Many standards are cheap to adopt: 16 of 21 already held in spotify-pomodoro, and a codemod moved the 169 places of one more | Seen, on one codebase | 2026-12-24 |
| The ratchet catches our own new code: needless work, a function that got too long, and slow hash maps in a file that its name had hidden | Seen, three times in a day | 2026-12-24 |

## How to tell which standard is best

A standard has to say what it improves, and is tested on that:

| It claims | The test | Do we have it? |
| --- | --- | --- |
| Faster or smaller | `make race` | Yes |
| Easier for agents to change | The same tasks in two versions of a codebase | [Ready](../dev/evals/premise/README.md), not run yet |
| Fewer bugs | None that we trust | No |

We thought about looking for the claimed bugs in the history of many repos, and did not build it. Most old versions no longer build, so lints cannot run on them. Big and busy files have more bugs anyway, which hides small effects.

## Experiments

| What | How we know | Date |
| --- | --- | --- |
| Race the same code against itself too. What it seems to gain is noise, and there is plenty of it | [Measured](../dev/evals/ladder/results.md) | 2026-12-24 |
| Prove that a check can fail and can pass before believing it. One build in which every place says its name showed that a hidden check missed 1 of 14 | Seen | 2026-12-24 |
| Rehearse with a pretend agent. That is free, and showed that our own `README.md` and a comment gave the agents hints | Seen | 2026-12-24 |
| Write down what you expect, and what each outcome will change, before the first run | Guess | 2026-12-24 |

## Tools

| What | How we know | Date |
| --- | --- | --- |
| Asking tree-sitter for the parent of a node searches from the top of the tree. Pass it along instead | Measured | 2026-12-24 |
| Cargo cannot tell two versions of a package apart, so each needs its own target directory, or lints answer for the wrong one | Seen, and a test holds it | 2026-12-24 |
| Git on Windows cannot read the full paths that Rust makes. Ask git for them | Seen, in CI | 2026-12-24 |
| Never put many files in `/tmp`. It ran out of inodes | Seen | 2026-12-24 |
