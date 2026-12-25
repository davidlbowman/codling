# typescript-silenced-error

Marked: every `@ts-ignore` and `@ts-nocheck`, with a reason or without, because neither goes away by itself, and every
`@ts-expect-error` that gives no reason. The mark is on the line with the comment. `TODO` is not a reason.
When reading the files, take the mark away first: `// @ts-expect-error //~` has no text after it.

Not marked: the reason right above the comment (test/pdf). It is a reason, although it is not on the same line. The same
words in strings and in documentation, and `@ts-check`.

test/gameLoop: TypeScript reads the last line of a block comment, so the one there works, and the mark is on that line.

Argued about (`//?`):
- dev/numbers: only the number of the error. It says which error is expected, but not why.
- test/i18n: `@ts-nocheck` in a generated file. Nobody maintains it, but its errors are hidden for good.
