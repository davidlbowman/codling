# typescript-node-imports

What `//?` means here, and how the marks were decided.

- Marked: imports, re-exports, `require`, `import()` and types such as `typeof import('os')` without `node:`.
- Not marked: strings that only name modules, code inside a string, and `path-to-regexp`, `crypto-js` or `./url`, which are not modules of Node.
- Code in tests is never marked.
