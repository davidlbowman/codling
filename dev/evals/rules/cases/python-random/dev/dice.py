import random
from dataclasses import dataclass


@dataclass
class Roll:
    values: list[int]

    @property
    def total(self) -> int:
        return sum(self.values)


def roll(count: int, sides: int = 6) -> Roll:
    return Roll([random.randint(1, sides) for _ in range(count)])  #~


def advantage() -> int:
    return max(roll(1, 20).total, roll(1, 20).total)


def shuffled(deck: list[str]) -> list[str]:
    copy = deck.copy()
    random.shuffle(copy)  #~
    return copy
