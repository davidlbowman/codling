# Questions

| Question | State | How |
| --- | --- | --- |
| Do agents do better in code that does one job one way? | In five of five codebases it is cheaper, from 1.25 to 4.8 times, and not more often right. `hard` had tasks that do go wrong, and could not settle it: only one of six tasks differed. `spread` repeats that kind | `rust-git`, `ts-http`, `rust-store`, `py-store`, `hard` |
| Is telling agents the standard enough, without moving old code? | It made them move the old code themselves, once `rust-git` had tasks about it | `rust-git`, version `told` |
| Does a half-finished migration mislead agents who write new code? | Yes, and one written line stops it | `half-moved` |
| Does a check help on top of telling? | Not that we can tell. Telling left 3 of 64, and the check 0 | `half-moved`, version `half-checked` |
| Does a rule drown among many? | Not clearly among 30 short ones, perhaps for Haiku. Longer files are open, and `company` is built for that but did not run | `many-rules` |
| Does a rule have to say exactly what to use? | Yes. Goals alone were broken in every run | `many-rules`, version `intent-30` |
| Do weaker models gain more from one way? | Yes in three of four, and nearly the same in `rust-store` | Two models in each set |
| Do our rules find what their sentences promise? | 61% on `test`, up from 36%. What is left mostly needs types | `dev/evals/rules/score.py` |
| Which standards make code faster? | Open, 1 of 5 so far | `make race` |
| How much of a mess is needed before it costs agents something? | 3 places already cost 1.3 to 1.8 times as much when a change has to reach all, and it grows with the number | `dose`: 1, 3, 7 and 14 places |
| Do agents make a mess again after it was cleaned up? | Not in a small clean app: 0 of 48 chains did, also without rules | `drift`: 8 tasks after each other |

## Dropped

| Question | Why |
| --- | --- |
| Do standards prevent bugs, judged by the history of many repos? | Old versions rarely build, and [studies](studies/rules.md) already find that lint warnings hardly predict bugs |
