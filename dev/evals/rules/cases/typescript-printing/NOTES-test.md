# typescript-printing

What `//?` means here, and how the marks were decided.

- Imports are not marked, because importing something does not do it yet. The line that uses it is.
- An expression over several lines is marked where it begins. If only an argument or callback inside goes against the sentence, that line is marked.
- Calls of a function in the same file that does it are not marked. The line inside is.
- `//?`: giving such a function another name or making it a default parameter, because nothing happens on that line yet.
- A first line `// in home` puts a file into `src/home/`, so nothing in it is marked.
- The console is `console` as well as stdout and stderr of the program, also as the target of a pipe, or file descriptor 2.
- `//?` in `build-logger.ts`: Consola and a Winston logger that writes to the console do in the end, but through a logger.
- `//?`: making a `Console`, and `groupEnd`, which prints nothing.
- A logger that was handed in, and a `Console` that writes to a file, are not marked.
- Code in tests is never marked.
