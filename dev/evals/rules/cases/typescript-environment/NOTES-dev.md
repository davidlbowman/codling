# typescript-environment

What `//?` means here, and how the marks were decided.

- Imports are not marked, because importing something does not do it yet. The line that uses it is.
- An expression over several lines is marked where it begins. If only an argument or callback inside goes against the sentence, that line is marked.
- Calls of a function in the same file that does it are not marked. The line inside is.
- `//?`: giving such a function another name or making it a default parameter, because nothing happens on that line yet.
- A first line `// in home` puts a file into `src/home/`, so nothing in it is marked.
- Marked: the line with `process.env` or `import.meta.env`, also handing all of it on.
- `//?`: `config()` of dotenv fills the variables but reads none of them, and reading from a const that holds `process.env`.
- An `env` handed in as a parameter is not marked.
- Code in tests is never marked.
