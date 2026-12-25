import time
from collections.abc import Callable
from functools import wraps
from typing import ParamSpec, TypeVar

P = ParamSpec("P")
T = TypeVar("T")
SLOWEST: dict[str, int] = {}


def timed(work: Callable[P, T]) -> Callable[P, T]:
    @wraps(work)
    def measured(*args: P.args, **kwargs: P.kwargs) -> T:
        before = time.perf_counter_ns()  #~
        try:
            return work(*args, **kwargs)
        finally:
            spent = time.perf_counter_ns() - before  #~
            SLOWEST[work.__name__] = max(SLOWEST.get(work.__name__, 0), spent)

    return measured


class Budget:
    def __init__(self, seconds: float, clock: Callable[[], float] = time.monotonic) -> None:  #?
        self.clock = clock
        self.end = clock() + seconds  #?

    def left(self) -> float:
        return self.end - self.clock()  #?
