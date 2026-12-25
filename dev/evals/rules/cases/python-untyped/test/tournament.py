import random
from typing import NamedTuple


class Match(NamedTuple):
    home: str
    away: str

    def winner(self, goals):  #~
        return self.home if goals[0] >= goals[1] else self.away


def draw(teams: list[str], seed: int | None = None) -> list[Match]:
    order = random.Random(seed).sample(teams, len(teams))
    return [Match(home, away) for home, away in zip(order[::2], order[1::2])]


def rounds(teams: list[str]) -> int:
    return max(len(teams) - 1, 0).bit_length()


def table(points: dict[str, int], *, reverse=True) -> list[str]:  #~
    return sorted(points, key=lambda team: points[team], reverse=reverse)
