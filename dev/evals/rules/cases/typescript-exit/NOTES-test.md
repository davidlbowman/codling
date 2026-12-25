# typescript-exit

What `//?` means here, and how the marks were decided.

- Imports are not marked, because importing something does not do it yet. The line that uses it is.
- An expression over several lines is marked where it begins. If only an argument or callback inside goes against the sentence, that line is marked.
- Calls of a function in the same file that does it are not marked. The line inside is.
- `//?`: giving such a function another name or making it a default parameter, because nothing happens on that line yet.
- A first line `// in home` puts a file into `src/home/`, so nothing in it is marked.
- Marked: `process.exit`, `Deno.exit`, killing the own process, `app.quit()` and `app.exit()` of Electron, and `program.error()` of Commander, which ends the program.
- `process.exit.bind(...)` given to a listener is marked, since nothing else ends the program there.
- `//?`: `window.close()` closes a window, not surely the program.
- Code in tests is never marked.
