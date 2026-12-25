# typescript-database

What `//?` means here, and how the marks were decided.

- Imports are not marked, because importing something does not do it yet. The line that uses it is.
- An expression over several lines is marked where it begins. If only an argument or callback inside goes against the sentence, that line is marked.
- Calls of a function in the same file that does it are not marked. The line inside is.
- `//?`: giving such a function another name or making it a default parameter, because nothing happens on that line yet.
- A first line `// in home` puts a file into `src/home/`, so nothing in it is marked.
- Marked: opening a pool or database, preparing and running statements, and every query in a transaction.
- Defining tables and models is not marked, and neither is SQL that is only text.
- Building a query that the caller awaits is marked, because there is no other line that runs it.
- `//?`: closing a connection.
- Code in tests is never marked.
