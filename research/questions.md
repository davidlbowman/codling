# Questions

| Question | State | How |
| --- | --- | --- |
| Do agents do better in code that does one job one way? | In three of three codebases it is cheaper, and not more often right. `py-store` is running, and `hard` is being built because the tasks were too easy | `rust-git`, `ts-http`, `rust-store` |
| Is telling agents the standard enough, without moving old code? | It made them move the old code themselves, once `rust-git` had tasks about it | `rust-git`, version `told` |
| Does a half-finished migration mislead agents who write new code? | Yes, and one written line stops it | `half-moved` |
| Does a check help on top of telling? | Not that we can tell. Telling left 3 of 64, and the check 0 | `half-moved`, version `half-checked` |
| Do weaker models gain more from one way? | Yes in two of three: 1.97 against 1.39 times, 4.8 against 2.4, and nearly the same in `rust-store` | Two models in each set |
| Do our rules find what their sentences promise? | 61% on `test`, up from 36%. What is left mostly needs types | `dev/evals/rules/score.py` |
| Which standards make code faster? | Open, 1 of 5 so far | `make race` |
| How much of a mess is needed before it costs agents something? | Being built | `dose`: 1, 3, 7 and 14 places |
| Do agents make a mess again after it was cleaned up? | Being built | `drift`: 8 tasks after each other |

## Dropped

| Question | Why |
| --- | --- |
| Do standards prevent bugs, judged by the history of many repos? | Old versions rarely build, and [studies](studies/rules.md) already find that lint warnings hardly predict bugs |
