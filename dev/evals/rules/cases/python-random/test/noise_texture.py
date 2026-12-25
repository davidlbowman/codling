"""Textures that look random. Every value comes from the position, so tiles fit together."""
from itertools import product
from math import floor, sin


def hash_noise(x: int, y: int, seed: int) -> float:
    value = sin(x * 12.9898 + y * 78.233 + seed) * 43758.5453
    return value - floor(value)


class Generator:
    """A linear congruential generator, as in the paper."""

    def __init__(self, seed: int) -> None:
        self.state = seed

    def random(self) -> int:
        self.state = (self.state * 1103515245 + 12345) % 2**31
        return self.state


def texture(size: int, seed: int) -> list[float]:
    return [hash_noise(x, y, seed) for x, y in product(range(size), repeat=2)]


def palette(seed: int, count: int) -> list[str]:
    random = Generator(seed)
    return [f"#{random.random() % 0xFFFFFF:06x}" for _ in range(count)]
