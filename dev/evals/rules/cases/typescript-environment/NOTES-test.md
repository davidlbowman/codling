# typescript-environment

What `//?` means here, and how the marks were decided.

- Imports are not marked, because importing something does not do it yet. The line that uses it is.
- An expression over several lines is marked where it begins. If only an argument or callback inside goes against the sentence, that line is marked.
- Calls of a function in the same file that does it are not marked. The line inside is.
- `//?`: giving such a function another name or making it a default parameter, because nothing happens on that line yet.
- A first line `// in home` puts a file into `src/home/`, so nothing in it is marked.
- Marked: `process.env`, `Deno.env`, `Bun.env`, and handing all of it to a library that checks it. `loadEnv` of Vite reads files and variables.
- `//?`: using what that library returned, and variables that a framework hands over (`c.env` and `env(c)` in Hono, `config.env` in Vite).
- Giving variables to another process or thread is not reading them.
- Code in tests is never marked.
