# typescript-type-imports

What `//?` means here, and how the marks were decided.

- One import with several names is marked once if any name is only used as a type.
- `keyof typeof X` in a type is use as a type. `in X`, `new X` and `X.member` are not.
- `//?` in `translate-batch.ts`: the name is imported and exported again, and the file does not say whether it is a type.
- Code in tests is never marked.
