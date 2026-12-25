# typescript-http

What `//?` means here, and how the marks were decided.

- Imports are not marked, because importing something does not do it yet. The line that uses it is.
- An expression over several lines is marked where it begins. If only an argument or callback inside goes against the sentence, that line is marked.
- Calls of a function in the same file that does it are not marked. The line inside is.
- `//?`: giving such a function another name or making it a default parameter, because nothing happens on that line yet.
- A first line `// in home` puts a file into `src/home/`, so nothing in it is marked.
- Marked: every request and making a client, also with a `fetch` or `HttpClient` that was handed in.
- `//?`: `inject(HttpClient)`, `open()` of a request, `EventSource`, and `cache.addAll`, which makes requests by itself.
- Answering requests of others, and types and settings for requests, are not marked.
- Code in tests is never marked.
