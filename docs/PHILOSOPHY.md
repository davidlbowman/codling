# Philosophy

Agents will write most code, so codebases should be written for them. A good codebase lets an agent make the next change quickly, without breaking anything.

This is where Codling starts, not a standard for everyone. Your codebase should have its own, and `codling skill` helps an agent write it with you.

## What we believe

1. **Prior art beats best practice.** An agent copies what the repo already does, whatever the docs say. So the repo has to be the best example of itself.
2. **There is one way to do each thing.** Two patterns for the same job is debt, even if both are good. Which one you pick matters less than having only one.
3. **Migrations get finished.** Half old and half new leaves two examples to copy.
4. **One change goes in one place.** If adding a layer means editing every caller, the structure is wrong, however tidy each function is. Middleware, a wrapper, a base client or a plain function will do. Code that changes together lives together.
5. **Choices are written down and enforced.** Code shows what you did, not which way wins. Each choice gets one line that agents always read, and one check that fails.
6. **Mistakes fail fast and loudly.** Types, linters and tests catch a wrong change in seconds, and say how to fix it.
7. **For now, write what a person could read.** Agents learned from people's code, so clear names, small functions and no copies help them too.
8. **Agents decide what counts.** When what helps agents and what people like come apart, agents win.

## Why we believe it

| | Evidence so far |
| --- | --- |
| 1 | When all code nearby did it one way, agents followed that over their own habits in [359 of 360 trials](https://arxiv.org/abs/2610.38244). That is about style. Whether the code worked did not change |
| 2, 3 | A guess. In the same study three nearby examples were copied 96% of the time, but nobody has measured mixed ones |
| 4 | A guess, from experience. `dev/evals/premise` is ready to test it, and 2 |
| 5 | In the same study, a rule that agents always load made them use the new way in 117 of 120 trials instead of 0, against all the old code. A check works better than a rule in prose: [88% against 67%](https://arxiv.org/abs/2603.00822) followed |
| 6 | A guess, from experience |
| 7 | Weak. Mid-sized models broke less in [code that scores well for people](https://arxiv.org/abs/2601.02200), but the best agents did equally well in both. In 660 trials, [cleaner code](https://arxiv.org/abs/2605.20049) did not raise success and saved 7% of the tokens. And many classic measures [did not explain](https://arxiv.org/abs/2606.21804) why agents do worse on agent-written code |

## Changing our minds

Agents change quickly, so every belief here can go. It should go when an experiment with current agents says so: the same task in two versions of a repo, comparing success, what broke and how long it took. Number 7 will probably be the first.

The same goes for your codebase. Choosing a new direction should be a normal thing to do: change the standard, move the old code over, and the check holds the new line.
