# What others measured about codebases and agents

Read on 2026-12-24. All are preprints. "Controlled" means that only one thing differed.

| Finding | Numbers | How |
| --- | --- | --- |
| [Cleaner code does not raise success, and saves some tokens](https://arxiv.org/abs/2605.20049) | Passed 91% and 92%. 7% to 8% fewer tokens, 34% fewer files read again | Controlled, 660 trials, 33 tasks, one agent |
| [Agents follow what the code nearby does](https://arxiv.org/abs/2610.38244) | The new way was used 0, 21, 49 and 96% of the time when 0 to 3 of 3 files nearby used it, and hardly ever because of files further away | Controlled, 5,625 trials, 4 agents. About style, not success |
| [A rule in writing beats the code around it](https://arxiv.org/abs/2610.38244) | 117 of 120 trials, against 0 without | Controlled. Same study |
| [A wrong rule in writing does too](https://arxiv.org/abs/2608.16630) | 0% did it right with an outdated standard, 33% with only code | Controlled, small |
| [Checks that run beat rules in prose](https://arxiv.org/abs/2603.00822) | 88% followed, against 67% | 300 tasks. The checks judged themselves |
| [Instruction files do not raise success](https://arxiv.org/abs/2602.11988) | Up to 20% more expensive | Controlled, 4 models, Python |
| [They do save time](https://arxiv.org/abs/2601.20404) | 29% less, median | Controlled, 124 changes, one agent |
| [Many rules about structure make agents fail more often](https://arxiv.org/abs/2605.06445) | 27 points fewer checks passed, from no rules to layers, a database and an ORM | Controlled, 100 tasks, mostly new code |
| [Agents clear a warning and keep the bug](https://arxiv.org/abs/2612.02421) | 9.7% to 51.5% of handlers that hide an error stayed wrong on real functions, mostly by naming the exception | Controlled, 7 agents, only traps |
| [Edits in many places are harder](https://arxiv.org/abs/2511.11012) | From 100% down to 87% solved, and from 92% to 73% | Not controlled, 404 bugs |
| [Agents write logic again that is already there](https://arxiv.org/abs/2609.35357) | In half of all chains of 5 tasks | Counted. Harm not measured |

**Nobody measured**, as far as we could find: one shared place against the same call in many places with the same task; duplication alone; file size alone; half-finished migrations over many changes; whether a lint adds something when the rule is already in writing.

**The strongest case against us:** the first study made code much messier and agents still succeeded as often. A mix changes which way agents choose, not whether the result works. One written rule outweighs all old code, so moving it may not be needed.
