# react-many-states

The sentence gives no number, so "one too many" is read this way: states that one function sets together, or of which one
can be worked out from another, are a group. A group needs one state, so its first is not marked and all others are.
A group of two counts.

Not marked: states that never change together, however they are used; one state holding an object; reducers, stores and
form libraries.

In dev/AddressForm the fields are also edited one by one, but "use my saved address" sets all four.
In test/LoginScreen the group is isSubmitting, isError, errorText. Email and password are typed one at a time.

In test/Kanban, `board` is not part of the group: a drop changes it once, and it cannot disagree with the drag.

Argued about (`//?`):
- dev/ReportFilters: six states that never change together. The sentence allows it, a limit on the number would not. The
  fifth and sixth are marked `//?`.
- test/useSelection: `open` and `everOpened` are set together once, but are already in a custom hook, which the sentence allows.
