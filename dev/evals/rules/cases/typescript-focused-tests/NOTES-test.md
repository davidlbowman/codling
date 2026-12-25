# typescript-focused-tests

What `//?` means here, and how the marks were decided.

- Marked: the line with `only`, also when it is an option (`only: true`), in brackets, or on a renamed test function.
- In `RuleTester` a case with `only: true` runs alone, so that line is marked.
- `only` in the code under test, and a method called `fit`, are not marked.
