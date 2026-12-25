def step[T: (int, float)](value: T, change: T) -> T:
    return value + change


class Simulation[State]:
    def __init__(self, state: State, *rules) -> None:  #~
        self.state = state
        self.rules = rules

    def run(self, steps: int) -> State:
        for _ in range(steps):
            for rule in self.rules:
                self.state = rule(self.state)
        return self.state

    def observe(self, callback, /, every: int = 1) -> None:  #~
        if every > 0:
            callback(self.state)

    if __debug__:
        def dump(self):  #~
            return repr(self.state)


type Rule[State] = "Simulation[State]"


async def later(simulation: Rule[int], steps: int) -> int:
    async def inner(count: int):  #~
        return simulation.run(count)

    return await inner(steps)
