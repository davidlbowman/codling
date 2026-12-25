# react-component-in-component

Marked: anything that makes a new component type while another component (or a hook) renders: functions, classes,
`memo`, `forwardRef`, `lazy`, `styled`, wrappers such as `withX(Y)`, and functions passed where a library wants a
component (`components={{ a: ... }}`, `ListEmptyComponent`). The line where it is declared.

Not marked: factories and wrappers called at module level, functions that are called and not rendered (`renderStop`),
render props, and picking an existing component (`const Chart = CHARTS[kind]`).

The dialog that the hook dev/useConfirm returns is marked too: a hook runs inside the component that calls it.

Argued about (`//?`):
- dev/Shipments: a `cell` of a table column. The library decides whether it is rendered as a component, and useMemo keeps it stable.
- test/Dashboard: a component in `useCallback` with no dependencies keeps its state, but is still declared inside.
