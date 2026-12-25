# typescript-printing

What `//?` means here, and how the marks were decided.

- Imports are not marked, because importing something does not do it yet. The line that uses it is.
- An expression over several lines is marked where it begins. If only an argument or callback inside goes against the sentence, that line is marked.
- Calls of a function in the same file that does it are not marked. The line inside is.
- `//?`: giving such a function another name or making it a default parameter, because nothing happens on that line yet.
- A first line `// in home` puts a file into `src/home/`, so nothing in it is marked.
- The console is `console` as well as stdout and stderr of the program.
- `console.error` given as a callback is marked, since nothing else prints there.
- `//?`: `console.time`, which prints nothing until `timeEnd`.
- Asking how wide the terminal is, and a printer on paper, are not marked.
- Code in tests is never marked.
