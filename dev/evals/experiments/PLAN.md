# The plan, written before the runs it is about

Version 2, on 2026-12-24. A first batch was stopped after a few minutes, because scoring broke for agents that added test files. Its results do not count, and neither do the 12 runs before it, which were a pilot. An agent whose only job was to attack the design then found the problems that this version fixes. No result of these runs was known when this was written.

## Every experiment

- Agents run in a container and can do anything inside their copy. They see neither the checks nor other copies.
- **Two questions, answered apart:** do agents get it right more often, and does it cost them less? Cost is the number of tokens the agent writes, over all finished runs, right or wrong.
- **Cheaper** means that the ratio of geometric means over the tasks that change the whole job, one task counting as much as another, has a 95% interval below 1. It is **much cheaper** when all of that interval is below 1/1.5.
- **Better** means a higher pass rate over all tasks, by a permutation test within each task, below 0.05.
- If both hold, one way wins. If only the cost does, we say "cheaper, not better". If they point apart, we say "a trade-off". Otherwise "not settled", and never "no difference".
- Tasks that add a feature are shown by themselves. So are time, price and new places.
- A run that did not finish, because of a limit or a timeout, is left out and counted out loud.
- Each model and each codebase is judged alone. A claim about code in general needs most codebases to agree.
- A lower cost for one place is partly plain arithmetic: 14 edits are more than one. What matters is by how much, and whether anything gets missed.

## `rust-git`

12 times each: 3 tasks, 3 versions, Sonnet 5.6 and Haiku 5.5, so 216 runs. `told` is `mixed` with a `CLAUDE.md` that says where git belongs, and is only compared with `mixed`. Known limit: this codebase is Codling, and a skill inside it says that code should have one way to do each thing. Every version has it.

## `rust-store`

Written on 2026-12-24, before any real run of it. 8 times each: 4 tasks, 2 versions, Sonnet 5.6 and Haiku 5.5, so 128 runs. It starts when `rust-git` is done, so that neither slows the other.

- The job is deciding which day or week a moment belongs to: in 1 place, or in 14 places in five styles.
- `day-start`, `week-start` and `clocks` change the job everywhere. `gaps` adds a command and is shown by itself.
- What we expect: a bigger difference in what gets missed than in `rust-git`, because the 14 places do not look alike, so searching for one word does not find them all.
- Known limits: an agent wrote the mess and the bug in it. The one place has just the openings that these tasks need, which helps `one-way`. The tasks say "everything", and the program is small, which helps `mixed`. Part of the mess is SQL, so the number of places and the number of languages cannot be told apart.
- One missed place fails a run, so we also report which commands were wrong.

## `half-moved`

Written on 2026-12-24, before any real run of it. 8 times each: 4 tasks, 4 versions, Sonnet 5.6 and Haiku 5.5, so 256 runs, after `rust-store`.

The codebase has a new and an old way to report failures, and both work. Agents add a feature to a module that is old in all three `half` versions. `half-told` also has the rule in `CLAUDE.md`, and `half-checked` a check to run too.

- The question here is not cost but **which way agents copy**: of the places a run adds, the share that is old. Medians and a permutation test within each task, below 0.05.
- **A half-finished migration misleads** if the share in `half` is above a half. **Telling helps** if it is lower in `half-told` than in `half`, and **a check helps** if it is lower in `half-checked` than in `half-told`. If telling already brings it below one in ten, a check has little left to add, and we say so.
- What we expect: agents follow the file they are in, telling fixes most of it, and nearly all runs pass.
- Known limits: following an old file is a fair choice, so "misled" is our word. `half-told` also differs by having a `CLAUDE.md` at all. The check counts the same way as we do.

## `py-store`

Written on 2026-12-24, before any real run of it. 8 times each: 5 tasks, 2 versions, both models, so 160 runs, after `half-moved`.

Changing the database in 1 place, or in 15. `actor`, `utc` and `overlap` change the whole job. `write-off` and `replace` are features and are shown by themselves.

- What we expect: cheaper with one way for `actor` and `utc`, and no difference for the features. For `overlap` one lock around everything works in both versions and hides any difference.
- Known limits: the mess was made from the clean version, and has 10% more code.

If the subscription runs out, later experiments are left out whole, and never cut short because of what they show.

## `ts-http`

Written on 2026-12-24, before any real run of it. 8 times each: 5 tasks, 2 versions, both models, so 160 runs, after `py-store`.

Calling other services in 1 place, or in 14 places in five styles. `run-id`, `busy` and `hang` change the whole job. `pickup` and `insure` are features and are shown by themselves.

- It started next to `rust-store` instead, before any result of either was looked at. That only changes the times.
- What we expect: cheaper with one way for the whole job. `insure` needs a new service, so it shows best whether a feature costs more in a mess.
- Known limits: 14 places is a lot for 3,000 lines, and one search finds them all, because they share their error type. Checks compare the most common ways that services fail, not all.

## `hard`

Written on 2026-12-24, before any real run of it. 12 times each: 6 tasks, 2 versions, Sonnet 5.6 and Haiku 5.5, so 288 runs. Up to 45 minutes for each run.

In all experiments before, nearly every run passed, so they could not show who makes fewer mistakes. This one is made for that. An app for agencies and their clients decides who may see what in 1 place, or in 23 that share no word to search for. A forgotten place shows one customer the data of another, and nothing fails.

- **What decides is the pass rate over all 6 tasks**, for each model alone, by the test within each task, below 0.05. If neither model shows a difference, "fewer mistakes" is not something we may promise, and `docs/PHILOSOPHY.md` has to say so.
- Shown by themselves: `owners` and `partners`, which have no shortcut; the features `follow` and `workload`, where 23 edits against 1 plays no part; how many of the 23 places are right in failed runs; and cost for `owners`, `partners`, `leave` and `moved`.
- What we expect: more mistakes in the version with 23 places, most of all for Haiku. For the features we do not know.
- Known limits: the mess was made from the clean version, by an agent that knew what it was for. The README has all rules, in both versions. If all runs pass again, the tasks are still too easy, and that is the result.
- **Afterwards:** the runner had put the old fixtures of tests back, so right solutions that gave the data a new field failed. That was changed after the results were known, for all runs alike, and it helps our side. `docs/LEARNINGS.md` has both numbers.

## `dose`

Written on 2026-12-24, before any real run of it. 8 times each: 4 tasks, 4 versions, both models, so 256 runs.

The app of `ts-http`, with 1, 3, 7 and 14 places that call other services. `run-id`, `busy` and `hang` change the whole job, and `insure` is a feature. `pickup` is left out, because it only has two levels.

- The question is **how few places are still worth cleaning up**. Cost for the whole job in versions with 3, 7 and 14 against the one with 1, by the same test as before. "Worth it" from the lowest number on where the 95% interval is above 1.
- Also shown: runs that forgot a place, and whether `insure` adds one more.
- What we expect: cost grows with the number, and 3 places already cost a little.
- Known limits: more places also mean more styles, and up to 11% more code. Do not pool this with `ts-http`, where the 14 are others.

## `drift`

Written on 2026-12-24, before any real run of it. 8 chains for each of 3 versions and both models: 48 chains of 8 tasks, so 384 runs. `chain.py` runs them. Each task is done by a new agent, in what the last one left behind.

A clean app where the clock, the database and errors are each in one place. `plain` says nothing about it, `told` has three lines in `CLAUDE.md`, and `checked` also has a check to run.

- **The question is whether agents make a mess of a clean codebase.** One number for each chain: the places outside the right one after step 8, all three jobs together. A permutation test over chains, for each model: `told` against `plain`, and `checked` against `told`, below 0.05.
- If `plain` stays at 0 in at least 7 of 8 chains, then clean code keeps itself clean for 8 tasks, and rules add nothing there. That speaks for moving old code and against needing a check.
- What we expect: Sonnet stays clean without rules, and Haiku drifts a little.
- Known limits: 8 tasks are few, the app is small and very regular, and the README names what the program promises.

## `many-rules`

Written on 2026-12-24, before any real run of it. 8 times each: 4 tasks, 4 versions, both models, so 256 runs. The version with one rule runs again too, and the older runs of `half-moved` are not mixed in.

The app of `half-moved`, with the rule about failures alone (`rules-01`), among 10, among 30, and among 30 that only name the goal and not what to use (`intent-30`). Seven other rules can be counted too, and are in all versions but the first.

- **Does a rule drown?** Runs whose new code breaks the rule about failures, in `rules-30` against `rules-01`. And runs that break any of the seven others, in `rules-30` against `rules-10`. A permutation test within each task, for each model, below 0.05.
- **Do exact names matter?** The same two for `intent-30` against `rules-30`. Losing here is partly built in for rules with a number.
- **Do rules work at all?** The seven others in `rules-10` against `rules-01`, which does not have them.
- What we expect: 30 short rules are followed nearly as well as 10, and goals alone clearly worse.
- Known limits: 30 rules are only about 700 words, and tasks are short. No loss here says little about 300 lines or a long session. `company` is for that.
