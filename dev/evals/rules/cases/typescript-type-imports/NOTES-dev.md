# typescript-type-imports

What `//?` means here, and how the marks were decided.

- One import with several names is marked once if any name is only used as a type.
- `typeof X` in a type is use as a type. `instanceof`, `extends`, `new` and calling are not.
- `//?` in `booking.service.ts`: Nest reads the types of constructor parameters while running, so `import type` would break it. The type of a method parameter without a decorator is not read, so that one is marked.
- Code in tests is never marked.
