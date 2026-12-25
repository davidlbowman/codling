from typing import Any, Generic, TypeVar

S = TypeVar("S")


class History(Generic[S]):
    def __init__(self, state: S):  #?
        self.states = [state]
        self.position = 0

    def push(self, state: S) -> None:
        del self.states[self.position + 1 :]
        self.states.append(state)
        self.position += 1

    def undo(self) -> S:
        self.position = max(self.position - 1, 0)
        return self.states[self.position]

    async def sync(self, server) -> None:  #~
        await server.send(self.states[self.position])

    def __getitem__(self, index):  #~
        return self.states[index]

    def merge(self, other: Any) -> Any:  #?
        return other
