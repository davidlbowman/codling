from collections.abc import Callable
from secrets import SystemRandom, randbelow as below

Pick = Callable[[int], int]


class Raffle:
    def __init__(self, pick: Pick = below) -> None:  #?
        self.pick = pick
        self.tickets: list[str] = []

    def enter(self, name: str, tickets: int) -> None:
        self.tickets.extend([name] * tickets)

    def draw(self) -> str:
        return self.tickets.pop(self.pick(len(self.tickets)))  #?


class Wheel:
    _source = SystemRandom()  #?

    def spin(self, fields: list[str]) -> str:
        return self._source.choice(fields)  #~


def lucky_number() -> int:
    return below(49) + 1  #~
