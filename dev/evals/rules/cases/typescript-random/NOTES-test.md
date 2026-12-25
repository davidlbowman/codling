# typescript-random

What `//?` means here, and how the marks were decided.

- Imports are not marked, because importing something does not do it yet. The line that uses it is.
- An expression over several lines is marked where it begins. If only an argument or callback inside goes against the sentence, that line is marked.
- Calls of a function in the same file that does it are not marked. The line inside is.
- `//?`: giving such a function another name or making it a default parameter, because nothing happens on that line yet.
- A first line `// in home` puts a file into `src/home/`, so nothing in it is marked.
- Marked: every call that makes a random value or id, also `new ObjectId()` and `chance.name()` without a seed.
- `//?`: `useId` makes ids that are not random, and making a generator (`customAlphabet`, `new Chance()`).
- `//?` in `sampling.ts`: `Math` as a default that can be replaced, and the use of it.
- Generators with a seed, and reading or checking ids, are not marked.
- Code in tests is never marked.
