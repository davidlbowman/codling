# typescript-database

What `//?` means here, and how the marks were decided.

- Imports are not marked, because importing something does not do it yet. The line that uses it is.
- An expression over several lines is marked where it begins. If only an argument or callback inside goes against the sentence, that line is marked.
- Calls of a function in the same file that does it are not marked. The line inside is.
- `//?`: giving such a function another name or making it a default parameter, because nothing happens on that line yet.
- A first line `// in home` puts a file into `src/home/`, so nothing in it is marked.
- Marked: opening, and every query, also through a repository, a collection, or `sql` and `tx` templates.
- `//?`: `new DataSource` connects only with `initialize()`, and a Kysely query that is only built runs only with `execute()`.
- An interface of their own with a method `find`, and `useQuery` of React Query, are not marked.
- Code in tests is never marked.
