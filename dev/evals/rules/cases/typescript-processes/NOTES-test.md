# typescript-processes

What `//?` means here, and how the marks were decided.

- Imports are not marked, because importing something does not do it yet. The line that uses it is.
- An expression over several lines is marked where it begins. If only an argument or callback inside goes against the sentence, that line is marked.
- Calls of a function in the same file that does it are not marked. The line inside is.
- `//?`: giving such a function another name or making it a default parameter, because nothing happens on that line yet.
- A first line `// in home` puts a file into `src/home/`, so nothing in it is marked.
- Marked: every call that starts a program, also with zx, Bun, node-pty, tinyexec and ShellJS.
- `//?`: `new Deno.Command` starts nothing until `output()`, and simple-git starts git by itself.
- `exec` of a database or of Redis, and an `exec` of their own type that was handed in, are not marked.
- Code in tests is never marked.
