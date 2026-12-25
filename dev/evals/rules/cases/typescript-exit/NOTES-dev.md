# typescript-exit

What `//?` means here, and how the marks were decided.

- Imports are not marked, because importing something does not do it yet. The line that uses it is.
- An expression over several lines is marked where it begins. If only an argument or callback inside goes against the sentence, that line is marked.
- Calls of a function in the same file that does it are not marked. The line inside is.
- `//?`: giving such a function another name or making it a default parameter, because nothing happens on that line yet.
- A first line `// in home` puts a file into `src/home/`, so nothing in it is marked.
- Marked: `process.exit()` and `process.abort()`, also in callbacks and under other names.
- `//?`: `process.exitCode = 1` does not end the program, but decides how it ends.
- Ending another process and listening to `exit` are not marked.
- Code in tests is never marked.
