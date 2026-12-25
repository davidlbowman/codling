# ruff: noqa: E741 - the letters are those of the paper, where l is a length
import math
from collections.abc import Callable
from functools import cached_property


class Beam:
    def __init__(self, l: float, w: float) -> None:
        self.l = l
        self.w = w

    @cached_property
    def moment(self) -> float:
        return self.w * self.l**2 / 8

    def curve(self) -> Callable[[float], float]:
        return lambda x: self.w * x * (self.l - x) / 2


def angle(rise: float, run: float) -> float:
    # The steepness is asked for thousands of times, so this has no check of its own.
    return math.degrees(math.atan2(rise, run))
