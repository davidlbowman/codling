# typescript-clock

What `//?` means here, and how the marks were decided.

- Imports are not marked, because importing something does not do it yet. The line that uses it is.
- An expression over several lines is marked where it begins. If only an argument or callback inside goes against the sentence, that line is marked.
- Calls of a function in the same file that does it are not marked. The line inside is.
- `//?`: giving such a function another name or making it a default parameter, because nothing happens on that line yet.
- A first line `// in home` puts a file into `src/home/`, so nothing in it is marked.
- Marked: reading the time, also with `diffNow`, `isToday`, `moment()` and `Temporal.Now`.
- `event.timeStamp` and the time given to `requestAnimationFrame` are handed in, so they are not marked.
- `//?` in `token.ts`: `jwt.sign` looks at the clock by itself.
- `//?` in `game-loop.ts`: `Date` as a default that can be replaced, and the use of it.
- Code in tests is never marked.
