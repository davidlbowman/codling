# typescript-throws-errors

What `//?` means here, and how the marks were decided.

- `throwError(() => ...)` of RxJS counts as throwing.
- `//?` in `shop-thunks.ts`: `rejectWithValue` rejects nothing, it returns a value for the reducer.
- `//?` in `abortable.ts`: `abort('text')` makes others reject with text, and `signal.reason` may be that text.
- Members of an enum are numbers or text, so throwing one is marked.
- Code in tests is never marked.
