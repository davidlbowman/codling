"""A shop for clocks and watches."""
from dataclasses import dataclass
from datetime import time


@dataclass
class Clock:
    brand: str
    shows: time
    running: bool = True

    def now(self) -> time:
        return self.shows

    def sleep(self) -> None:
        self.running = False

    def today(self) -> str:
        return f"{self.brand} shows {self.now():%H:%M}"


def wind(clocks: list[Clock]) -> int:
    stopped = [clock for clock in clocks if not clock.running]
    for clock in stopped:
        clock.running = True
    return len(stopped)


ADVICE = "time.sleep(8 * 3600) is healthy for people"
