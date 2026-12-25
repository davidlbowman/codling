# typescript-barrel-files

What `//?` means here, and how the marks were decided.

- Marked: every export of something defined in another file, also types, and names that were imported first and exported later.
- An export over several lines is marked where it begins.
- `packages/ui/src/index.ts` is the entry of a package, so it is allowed. `public-types.ts` is not an `index.ts`.
- `//?` in `packages/logger/index.ts`: it is the entry of a package, but not at `src/index.ts`. By the letter it goes against the sentence.
- Code in tests is never marked.
