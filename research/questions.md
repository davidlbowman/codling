# Questions

| Question | State | How |
| --- | --- | --- |
| Do agents do better in code that does one job one way? | In two of two codebases it is cheaper, and not more often right. Two more are running | `rust-git` and `ts-http` are done, then `rust-store` and `py-store` |
| Is telling agents the standard enough, without moving old code? | It made them move the old code themselves, once `rust-git` had tasks about it | `rust-git`, version `told`. `half-moved` is next |
| Does a half-finished migration mislead agents who write new code? | Planned, ready to run | `half-moved` |
| Does a check help on top of telling? | Planned, ready to run | `half-moved`, version `half-checked` |
| Do weaker models gain more from one way? | Yes in two of two: 1.97 against 1.39 times, and 4.8 against 2.4 | Two models in each set |
| Do our rules find what their sentences promise? | 61% on `test`, up from 36%. What is left mostly needs types | `dev/evals/rules/score.py` |
| Which standards make code faster? | Open, 1 of 5 so far | `make race` |
| How much of a mess is needed before it costs agents something? | Open | Versions with 3, 7 and 14 places |
| Do agents make a mess again after it was cleaned up? | Open | Several tasks after each other in one codebase |

## Dropped

| Question | Why |
| --- | --- |
| Do standards prevent bugs, judged by the history of many repos? | Old versions rarely build, and [studies](studies/rules.md) already find that lint warnings hardly predict bugs |
