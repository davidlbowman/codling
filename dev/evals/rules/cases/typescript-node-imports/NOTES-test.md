# typescript-node-imports

What `//?` means here, and how the marks were decided.

- Marked: imports, `require` made with `createRequire`, and `typeof import()` without `node:`. An import over several lines is marked where it begins.
- `buffer/` and `util/` with a slash at the end are packages, so they are right without `node:`.
- `//?` in `prompt.ts`: `process.getBuiltinModule('os')` can only mean Node, but it is no import.
- Code in tests is never marked.
