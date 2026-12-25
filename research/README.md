# Research

What we want to know, how we find out, and what we found. It grows when a question matters, and shrinks when one is settled.

| File | What it is |
| --- | --- |
| `questions.md` | Every question, its state, and the experiment that answers it |
| `studies/` | What others measured, and which practices respected codebases enforce |
| `../docs/LEARNINGS.md` | What came of it all, in a line each |
| `../dev/evals` | The eval sets themselves, and the runners |

## Eval sets

| Set | It measures | Uses agents |
| --- | --- | --- |
| `dev/evals/rules` | Whether each rule finds what its sentence promises, on labeled code. Seconds, free | No |
| `dev/evals/ranking` | Whether we point at the code that later needs fixes | No |
| `dev/evals/ladder` | Whether a change makes code faster or smaller | No |
| `dev/evals/experiments` | Whether agents do better in one version of a codebase than in another | Yes |
| `dev/evals/agent` | Whether work orders help agents | Yes |

An eval set is something that runs and gives a score. `studies/` is only reading.

## How a set grows and shrinks

- **It gets in** with one question, a written plan that says which result means what, and proof that its checks can fail and can pass.
- **It stays** while its answer could still change a decision, or it guards something we ship.
- **A task leaves** when every version always passes it at the same price, because it cannot tell anything apart. One that is wrong or unclear leaves at once, and its results with it.
- **A question is settled** when two codebases and two models agree. Then its learning stays, and its set only runs again when a new kind of model comes out.
- Results are never deleted because we do not like them. What was dropped, and why, stays in `questions.md`.
