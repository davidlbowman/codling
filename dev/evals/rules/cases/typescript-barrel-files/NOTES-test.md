# typescript-barrel-files

What `//?` means here, and how the marks were decided.

- Marked: every export of something defined elsewhere, also from npm packages, also as `default` or as a namespace.
- `src/index.ts` and `packages/client/src/index.ts` are entries of packages, so they are allowed. `search-index.ts` is not an `index.ts`.
- `//?` in `jobs/index.ts`: a new const that only gives an imported function another name.
- An object that collects imported functions, as `handlers` there, is something new and not marked.
- Code in tests is never marked.
