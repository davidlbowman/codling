# typescript-throws-errors

What `//?` means here, and how the marks were decided.

- `//?` in `account-loader.ts`: React Router wants a `Response` or `data()` thrown. That is neither text nor a plain object, but has no message and no stack.
- Rethrowing what was caught is not marked, since nobody knows here what it is.
- Methods of their own called `reject` are not marked.
- Code in tests is never marked.
