from collections.abc import Iterator
from typing import Protocol


class Clock(Protocol):
    def time(self) -> float: ...

    def sleep(self, seconds: float) -> None: ...


def ease(progress: float) -> float:
    return progress * progress * (3 - 2 * progress)


class Animation:
    def __init__(self, start: float, end: float, seconds: float) -> None:
        self.start, self.end, self.seconds = start, end, seconds

    def frames(self, clock: Clock, rate: int = 30) -> Iterator[float]:
        began = clock.time()
        while (passed := clock.time() - began) < self.seconds:
            yield self.start + (self.end - self.start) * ease(passed / self.seconds)
            clock.sleep(1 / rate)
        yield self.end


def timestamp(frame: int, rate: int) -> str:
    seconds, rest = divmod(frame, rate)
    return f"{seconds // 60:02}:{seconds % 60:02}.{rest:02}"
