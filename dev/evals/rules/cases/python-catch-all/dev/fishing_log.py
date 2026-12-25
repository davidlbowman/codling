"""Fish that we catch. We catch everything, except those that are too small."""
from dataclasses import dataclass


class TooSmall(Exception):
    pass


@dataclass
class Fish:
    kind: str
    centimeters: int


def catch(fish: Fish, minimum: int) -> Fish:
    if fish.centimeters < minimum:
        raise TooSmall(fish.kind)
    return fish


def catch_all(found: list[Fish], minimum: int) -> list[Fish]:
    kept = []
    for fish in found:
        try:
            kept.append(catch(fish, minimum))
        except TooSmall:
            fish.centimeters = 0
    return kept


RULE = "except: pass is how you lose a fish"
