# typescript-any

Marked: every `any` that is written, in annotations, casts, generics, aliases and index signatures, once per line. An
alias is marked where it is made and not where it is used. Also marked is a value that is `any` although nobody wrote it
and that is then used unchecked: `response.json()`, `JSON.parse`, `req.body`, `z.any()`. "The compiler checks every value"
includes those, even though a rule that looks for the word cannot see them.

Not marked: the same calls when the result goes to `unknown` or straight into a parser, the word in names and texts,
`catch (error)` without a type (`unknown` in strict mode), `expect.any`.
In test/anyOf `any` is a value and `Any` a type of its own.

Argued about (`//?`):
- dev/debounce: `(...args: any[]) => void` as a constraint. `never[]` works too, but `any[]` is what most people and the
  standard library write, and the caller stays fully checked.
- dev/ChartTooltip: a value that recharts types as `any` gets a type at once. Nobody checked it, but `any` goes no further.
- test/analytics.d.ts: `declare module 'old-carousel'` makes everything in it `any`, but the package has no types.
