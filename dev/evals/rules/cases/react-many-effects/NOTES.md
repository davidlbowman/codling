# react-many-effects

The sentence gives no number, so "one too many" is read this way: an effect is one too many when an earlier effect of
the same component sets the state it depends on. The first effect of a chain is not marked, every later one is.
This also counts a chain of only two, where the state goes through a reducer, an atom or a helper function.

Not marked: effects that do not touch each other, up to three; effects in a custom hook (usePresence).
The last effect of a chain is marked even when it sets no state itself, as in dev/QuizTimer and test/ImageCropper.

Argued about (`//?`):
- dev/AuctionRoom, `useLayoutEffect`: it only scrolls to what another effect loaded, so nothing follows from it.
- dev/AppShell: five effects that have nothing to do with each other. The sentence allows it, a limit on the number would
  not. The fourth and fifth are marked `//?`.
