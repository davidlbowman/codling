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
| Easier for agents to change | The same tasks in two versions of a codebase | Yes, `dev/evals/experiments`. Its first counted runs are under way |
| Fewer bugs | None that we trust | No |

We thought about looking for the claimed bugs in the history of many repos, and did not build it. Most old versions no longer build, so lints cannot run on them. Big and busy files have more bugs anyway, which hides small effects.

## Does one way of doing things help agents?

`rust-git`: 215 finished runs on 2026-12-24, in versions of Codling where git starts in 1 place or in 14. The [plan](../dev/evals/experiments/PLAN.md) was written first.

| What | How we know | Date |
| --- | --- | --- |
| **It did not make agents get it right more often.** Every run passed, in every version, also with the weakest model. So these tasks are too easy to show a difference, if there is one | Measured | 2026-12-24 |
| **It made changes to the whole job cheaper.** With 14 places, Haiku 5.5 wrote 1.97 times as much (1.65 to 2.35), and Sonnet 5.6 wrote 1.39 times as much (1.24 to 1.57) | Measured, one codebase | 2026-12-24 |
| **It made a new feature no cheaper.** Both models wrote about the same | Measured, one task | 2026-12-24 |
| **One sentence in `CLAUDE.md` made agents clean up unasked.** With it, 47 of 47 runs that changed the whole job also moved all or nearly all git calls into one place. Without it, 27 of 48 did. That is 1.3 to 1.8 times as much work, but once | Seen, not what the plan was about | 2026-12-24 |
| **The weaker model adds to a mess, unless it is told.** Haiku added new git calls outside the one place in 5 of 12 runs for a feature, and in 0 of 12 with the sentence. Sonnet never did | Seen, few runs | 2026-12-24 |

`ts-http`: 160 finished runs on 2026-12-24, in versions of a TypeScript app that calls other services in 1 place or in 14.

| What | How we know | Date |
| --- | --- | --- |
| **Changes to the whole job are much cheaper again.** With 14 places, Haiku wrote 4.8 times as much (4.2 to 5.4), and Sonnet 2.4 times as much (2.25 to 2.6) | Measured, second codebase | 2026-12-24 |
| **Not more often right, as far as we can tell.** All runs passed but 2: Haiku in the version with 14 places, 2 of 8 for one task. That can be chance | Measured | 2026-12-24 |
| Both of those forgot the same one place of 14, which downloads a label. The report we read says that all is covered. One place cannot be forgotten like that | Seen, 2 runs | 2026-12-24 |
| **A mess grows.** All 16 runs that had to call a new service added one more separate place where there were 14, and none did where there was 1. It cost them about the same | Seen, both models | 2026-12-24 |

`rust-store`: 128 finished runs on 2026-12-24, in versions of a Rust app that works out days and weeks in 1 place or in 14 that do not look alike.

| What | How we know | Date |
| --- | --- | --- |
| **Cheaper to change a third time.** With 14 places, Haiku wrote 1.6 times as much (1.5 to 1.8), and Sonnet 1.5 times as much (1.3 to 1.6) | Measured, third codebase | 2026-12-24 |
| **Every run passed.** We had expected agents to miss places that do not look alike. They did not | Measured, and we were wrong | 2026-12-24 |

`py-store`: 158 finished runs on 2026-12-24, in versions of a Python app that changes its database in 1 place or in 15.

| What | How we know | Date |
| --- | --- | --- |
| **Cheaper to change a fourth time**, 1.9 times for Haiku (1.6 to 2.15) and 1.35 times for Sonnet (1.25 to 1.5). New features cost the same | Measured, fourth codebase | 2026-12-24 |
| Right as often. The only wrong run of 158 was in the clean version | Measured | 2026-12-24 |

`half-moved`: 256 finished runs on 2026-12-24, in an app that moves from an old way to report failures to a new one. All but 1 passed.

| What | How we know | Date |
| --- | --- | --- |
| **Agents copy the old way in old files.** In a half-finished move, Sonnet used the old way in 28 of 32 runs and Haiku in 24 of 32. The stronger model did it more | Measured, one codebase | 2026-12-24 |
| **One line in `CLAUDE.md` that names the way stops nearly all of it:** 0 of 32 for Sonnet and 3 of 32 for Haiku | Measured, by chance below 0.001 | 2026-12-24 |
| **A check on top left none in 64 runs.** That is too close to 3 of 64 to tell them apart | Measured | 2026-12-24 |

So: write the standard down first, which costs one line. Then move old code when that part changes often, because it is cheaper to change afterwards. A check is for what slips through, and we have not seen it matter yet.

`hard`: 288 finished runs on 2026-12-24, in versions of an app that decides who may see what in 1 place or in 23 that share no word.

| What | How we know | Date |
| --- | --- | --- |
| **Still no proof of fewer mistakes.** With 23 places, 3 points fewer runs passed for Haiku and 7 fewer for Sonnet, which can be chance | Measured, as planned | 2026-12-24 |
| After we repaired a mistake in our scoring it is 8 points for both, by chance 0.046 and 0.11. We repaired it when we knew the results, so this proves nothing either | Measured, not as planned | 2026-12-24 |
| **A new idea that touches everything may be where a mess hurts.** Sharing projects with other organizations was right in 24 of 24 runs with 1 place, and in 13 of 24 with 23. A simpler rule that also touches everything was right nearly always in both | Seen in one task of six. `spread` tests it again | 2026-12-24 |
| The hardest task was a vague bug report, and it was as hard in clean code: 9 of 24 right, and 7 of 24 | Measured | 2026-12-24 |
| Features were right in all 96 runs, in both | Measured | 2026-12-24 |
| A fifth time cheaper to change: 1.54 times for Haiku (1.4 to 1.7), and 1.25 for Sonnet (1.2 to 1.3) | Measured | 2026-12-24 |

`many-rules`: 256 finished runs on 2026-12-24, in one app whose `CLAUDE.md` has 1, 10 or 30 rules, or 30 that name only the goal.

| What | How we know | Date |
| --- | --- | --- |
| **Exact words matter most.** With 30 goals and nothing on what to use, all 64 runs broke at least one of seven rules. With exact rules 25 of 64 did. Two or three of the seven have a limit that nobody can guess from the goal, so a part of this is built in | Measured, as planned | 2026-12-24 |
| **Written, exact rules work.** Without the seven rules all 64 runs broke one, and 19 of 64 with them | Measured, as planned | 2026-12-24 |
| 30 rules were not clearly worse than fewer. For Haiku the rule about failures was broken in 9 of 32 runs, against 5 of 32 when it stood alone, which can be chance. For Sonnet it was 0 and 0 | Measured, as planned | 2026-12-24 |
| But a rule may drown for a small model: Haiku broke that one in 1 of 32 runs among 10 rules, and in 9 of 32 among 30 | Seen, a comparison that we did not plan | 2026-12-24 |
| Rules cost something. Haiku wrote about 1.6 times as much with 10 or 30 rules as with one, and Sonnet 1.15 to 1.2 times | Seen, not planned | 2026-12-24 |

`dose`: 256 finished runs on 2026-12-24, in the app of `ts-http` with 1, 3, 7 or 14 places that call other services.

| What | How we know | Date |
| --- | --- | --- |
| **Three places already cost something**, when a change has to reach all of them. Agents wrote 1.8, 2.8 and 4.4 times as much with 3, 7 and 14 places for Haiku, and 1.3, 1.9 and 2.45 times for Sonnet. Every interval is above 1 | Measured, as planned, in one app | 2026-12-24 |
| The feature cost about the same with 1 place and with 14 | Measured | 2026-12-24 |
| Haiku forgot places in 5 of 72 runs that change the whole job with 3 or more places, and in 0 of 24 with one. Sonnet never did. This can be chance | Measured | 2026-12-24 |
| **One shared way is enough to be found, also in a mess.** All 48 runs that needed a new service in versions with 3 to 14 places used the shared one, though in the messiest only one caller did. In `ts-http`, where the messy version had none, all 16 wrote another of their own. In `half-moved` agents did copy the old way, so this is not always so | Seen, by comparing two experiments | 2026-12-24 |

`drift`: 48 chains of 8 tasks on 2026-12-24, each task by a new agent, in a small Python app that starts clean. 384 finished runs.

| What | How we know | Date |
| --- | --- | --- |
| **Clean code stayed clean, without any rule.** After 8 tasks not one of the 48 chains read the clock, wrote to the database or reported an error outside the place for it. Rules and a check had nothing to add | Measured, as planned. A second search found none either, and planted ones are counted | 2026-12-24 |
| We expected Haiku to drift a little, and it did not. The app is small and very regular, 8 tasks are few, and only three jobs were counted | Measured | 2026-12-24 |
| How often the tasks were right says nothing here. All 48 chains failed the same hidden check, and three others failed for nearly all runs of one model, so the checks probably ask for more than the tasks say | Seen, not looked into | 2026-12-24 |

So far the promise we can keep is "cheaper to change, more so for small models", and "agents follow what is written down". It is not "fewer mistakes".

## Do written and enforced rules hold in real teams?

The history of 24 public codebases with 124 to 2,931 authors each. It is our first evidence from real life. [The study](../research/studies/team-rules.md) has every rule and what it cannot show.

| What | How we know | Date |
| --- | --- | --- |
| **Enforced rules hold better than written ones.** New places that go against a rule fell to 0.05 of what they were for 15 enforced rules, and to 0.31 for 29 that are only written. Teams enforce what is easy to check, so the real gap may be smaller | Measured, but nobody drew lots | 2026-12-24 |
| **Written rules do not fail, they leak.** Part of their fall would have come anyway: without any rule it was 0.68, and chance gives that difference in 10% of shuffles | Measured, unsure | 2026-12-24 |
| **Old code goes away when new places are stopped.** There are more places now than at the start for 16 of 29 written rules, and for 1 of 15 enforced ones | Measured | 2026-12-24 |
| **Outdated and contradicting rule files are rare in these codebases.** About 1 in 100 names they mention is outdated. We had expected this to be the big problem. Private codebases may be worse | Measured, by names only | 2026-12-24 |
| Teams did all 16 with linters or short scripts of their own. This speaks for enforcing, and not yet for Codling | Seen | 2026-12-24 |
| Only about 1 in 7 written rules can be checked exactly from the code | Read once, 96 lines | 2026-12-24 |

## What speaks against us

| What | How we know | Date |
| --- | --- | --- |
| Asking agents for more structure makes them fail more often, 27 points in one study. A standard has to earn its place, and a codebase should have few | [Others measured](../research/studies/agents.md) | 2026-12-24 |
| A rule about hidden errors can be satisfied while the bug stays. It has to ask for passing the error on or for a reason, and not for a narrower `except` | [Others measured](../research/studies/agents.md) | 2026-12-24 |
| Good codebases read the environment, call services and start programs in a few places without any rule. The clock, random values and the database are everywhere, also in the best code | [Counted in 6 Python apps](../research/studies/python-practices.md) | 2026-12-24 |

## Our rules

| What | How we know | Date |
| --- | --- | --- |
| Our first 15 rules for Python found 127 of 166 lines on `dev`, with 2 false alarms. After reading what they missed, 158 and none. The second number says too much, because it is the code we improved them on | Measured | 2026-12-24 |
| `with subprocess.Popen(..)` starts a program and `a: subprocess.Popen` does not, but both name it. So a ban can end with `()` to be only about calls | Seen, in Python | 2026-12-24 |
| A rule that looks right finds too much until it meets other code. `environ` is also what servers call a request, and `quota.commit()` has no database | Seen, on `dev` and in 6 Python applications | 2026-12-24 |
| Our 30 rules found 36% of what their sentences promise on `test`, and 67% of what they reported was right. Agents that only saw `dev` improved them to 61% and 91% | [Measured](../dev/evals/rules/baseline.json) on 600 lines | 2026-12-24 |
| The labels are the opinion of agents, one for each group. For Rust they had read `CLAUDE.md`, which names many of our rules, so those scores may flatter us | Seen | 2026-12-24 |
| With 14 more rules for TypeScript and 15 for Python, 59 rules find 59% on 688 hidden lines, and 95% of what they report is right | [Measured](../dev/evals/rules/baseline.json) | 2026-12-24 |
| When many rules get worse in the same way, look for one cause. 39 of 40 false alarms in Python were in `conftest.py`, which we did not know is for tests | Measured | 2026-12-24 |
| Rules that allow a job in one place named one or two libraries and missed all others. `rust-processes` and `rust-http` found nothing on `test`, which uses other libraries. Now they find 62% and 40% | Measured, 23 lines | 2026-12-24 |
| Scores on code that was used for improving say too much: the React and TypeScript rules reach 100% there, and about 80% on code that nobody looked at | Measured | 2026-12-24 |
| Before that, `NOTES.md` told the agent that improved the React and TypeScript rules about a few hidden cases, so their score is a little too good. `NOTES.md` must not describe `test` | Seen | 2026-12-24 |
| Finding imports that are only used as types needs no type checker: the names left over after looking for every use as a value. On vscode and cal.com, 19,780 places agreed with what TypeScript itself drops from the program, and none was wrong. Moving 201 files gave the same JavaScript as before. Files with decorators are left out, which is more than half of what is there in vscode | Measured, against `transpileModule` | 2026-12-24 |
| A database rule that looks for SQL also found 14 queries to Salesforce, and a rule for zx found `usePwsh()`. Only reading what is found on real code showed it | Seen, in cal.com and vscode | 2026-12-24 |
| Rules about one named thing, such as `unsafe` or `allow`, find nearly all of it. Rules about meaning, such as the order of a hash map or state that changes together, find almost nothing | Measured, few lines each | 2026-12-24 |

## Experiments

| What | How we know | Date |
| --- | --- | --- |
| 12 runs as a pilot, so no proof: agents got it right as often with git in 14 places as in 1, and wrote more to change them all. For a new feature there was no difference | Seen, 2 runs of each | 2026-12-24 |
| A score of exactly 0 is more likely a broken scorer than a broken rule. Ours silenced every lint with one line, and 7 rules seemed to find nothing | Seen | 2026-12-24 |
| Let an agent attack the design before the counted runs. It found that our rule could say we were right while agents did worse | Seen | 2026-12-24 |
| Race the same code against itself too. What it seems to gain is noise, and there is plenty of it | [Measured](../dev/evals/ladder/results.md) | 2026-12-24 |
| Prove that a check can fail and can pass before believing it. One build in which every place says its name showed that a hidden check missed 1 of 14 | Seen | 2026-12-24 |
| Rehearse with a pretend agent. That is free, and showed that our own `README.md` and a comment gave the agents hints | Seen | 2026-12-24 |
| Write down what you expect, and what each outcome will change, before the first run | Guess | 2026-12-24 |

## Tools

| What | How we know | Date |
| --- | --- | --- |
| Join all tree-sitter queries of a language into one. Each query alone goes through every file again. 27 standards took 19.5 seconds of CPU, and 7.7 joined, with the same 1,228 places | Measured | 2026-12-24 |
| Getting queries ready costs more than searching a small codebase, about 2 seconds of CPU for 27 standards. Now it happens side by side | Measured, on a busy computer | 2026-12-24 |
| Asking tree-sitter for the parent of a node searches from the top of the tree. Pass it along instead | Measured | 2026-12-24 |
| Cargo cannot tell two versions of a package apart, so each needs its own target directory, or lints answer for the wrong one | Seen, and a test holds it | 2026-12-24 |
| Git on Windows cannot read the full paths that Rust makes. Ask git for them | Seen, in CI | 2026-12-24 |
| Never put many files in `/tmp`. It ran out of inodes | Seen | 2026-12-24 |
