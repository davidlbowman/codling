import time
from dataclasses import dataclass, field


@dataclass
class Clock:
    offset: float = 0.0
    laps: list[float] = field(default_factory=list)

    def now(self) -> float:
        return time.monotonic() + self.offset

    def utcnow(self) -> float:
        return time.time() + self.offset

    def lap(self) -> float:
        self.laps.append(self.now())
        return self.laps[-1] - self.laps[0]


def measure(clock: Clock) -> str:
    started = clock.now()
    clock.lap()
    return f"datetime.now() would be wrong here: {clock.now() - started:.3f}s"
