from collections.abc import Sequence
from random import Random, choices, random as chance


class Balancer:
    def __init__(self, servers: Sequence[str], weights: Sequence[float]) -> None:
        self.servers = servers
        self.weights = weights
        self.fixed = Random(7)  #?

    def pick(self) -> str:
        return choices(self.servers, weights=self.weights)[0]  #~

    def canary(self, share: float) -> bool:
        return chance() < share  #~

    def order(self, source: Random) -> list[str]:
        return source.sample(self.servers, k=len(self.servers))  #?


def backoff(attempt: int) -> float:
    return min(60.0, 2**attempt) * (0.5 + chance() / 2)  #~
