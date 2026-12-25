# typescript-files

What `//?` means here, and how the marks were decided.

- Imports are not marked, because importing something does not do it yet. The line that uses it is.
- An expression over several lines is marked where it begins. If only an argument or callback inside goes against the sentence, that line is marked.
- Calls of a function in the same file that does it are not marked. The line inside is.
- `//?`: giving such a function another name or making it a default parameter, because nothing happens on that line yet.
- A first line `// in home` puts a file into `src/home/`, so nothing in it is marked.
- Marked: every call that reads, writes or lists files, also by libraries (`writeFile` of ExcelJS, `toFile` of sharp).
- `//?`: `Bun.file()` only names a file until it is read, and `express.static()` reads files later by itself.
- A tree in memory and a bucket with the same method names are not marked.
- Code in tests is never marked.
