# typescript-double-cast

Marked: whatever turns a type into one that has nothing to do with it without a check: two casts in a row through
`unknown`, `any`, `never`, `object` or an alias of those, the same with angle brackets, the same through a variable, and
functions that do it for their caller (`lookup<T>`, `as<T>`). For a detour through a variable, the mark is where the
value gets its new type.

Not marked: one cast to a type that overlaps (`string` to a brand, `Object.keys` to `keyof T`), `as const`, a cast to
`unknown` that is then parsed, type guards. `lookup` in dev/registry is marked because its caller chooses the type.
"A type is only what we checked" read strictly forbids every cast. That reading was not used, because the second sentence says
which casts are meant.

Argued about (`//?`):
- dev/settings, `fromQuery`: the value already fits the type, so the detour hides nothing today. The mark is on the line with
  the cast, not where the object starts.
