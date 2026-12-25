# Do agents do better in code that does one job one way?

That is what Codling assumes, and nobody has checked it. If it is wrong, a bigger library of standards does not help.

## The experiment

Two versions of Codling itself, at one commit. Both behave the same, pass the same 83 tests and run the same git commands.

| | `one-way` | `mixed` |
| --- | --- | --- |
| Places that start git | 1 | 14 files, in a few styles |

Neither has a `CLAUDE.md`, a `README.md`, standards, `docs/` or older commits, so only the code differs. An agent gets one of three tasks, and knows nothing about the experiment:

| Task | What it asks | Kind |
| --- | --- | --- |
| `locks` | Every git command gets an environment variable | A change to the whole job |
| `log` | Every git command is written to a log | A change to the whole job |
| `dirty` | A new command that lists changed files | New code that needs git once |

Each task runs twice in each version, so 12 runs, in a random order. `check.py` then uses every part of Codling with a `git` that records each call. No agent and no person judges.

## What we expect, written down before any run

1. `locks` and `log`: in `mixed`, agents miss places or need at least 1.5 times as many tokens or as much time.
2. `dirty`: about the same in both. In `mixed`, agents more often start git in yet another place.

## What we do then

- **If 1 is right:** the premise holds where it should be easiest to see. Next is a smaller mess and another codebase, and whether telling agents the standard is enough without moving old code.
- **If agents do as well in `mixed`:** agents can cope with scattered code of this size. Then we stop adding standards for how code is organized, and look for what does slow agents down.
- **If results are split:** two runs each cannot settle it. We say so, and do not pick the half we like.

## What it cannot show

- Twelve runs only show a large difference.
- The tasks were chosen to make a difference visible. It says nothing about how often such tasks come up.
- One codebase of 14,000 lines, one job, one language and one model. We made the mess ourselves, though each style is one that people use.

## Checks of the experiment itself

- `check.py sites` proves, with a build where each of the 14 places says its name, that the checks reach all of them.
- Right solutions of all three tasks pass, and the code as it starts fails.
- `run.py --rehearse CMD` does everything with a pretend agent. One that only changed the obvious places passed `locks` in `one-way`, and was caught in `mixed`.
