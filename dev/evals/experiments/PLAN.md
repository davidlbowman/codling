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
