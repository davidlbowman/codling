# needs: numpy, arrow
from typing import Generic, TypeVar

import arrow
import numpy as np
from datetime import datetime

T = TypeVar("T")


class Window(Generic[T]):
    def __init__(self, items: list[T], since: datetime, until: datetime) -> None:
        self.items = items
        self.since = since
        self.until = until


def last_hour(lines: list[str]) -> Window[str]:
    until = arrow.utcnow()
    return Window(lines, until.shift(hours=-1).datetime, until.datetime)


def whole_day(lines: list[str]) -> Window[str]:
    start = arrow.now("Asia/Tokyo").floor("day")
    return Window(lines, start.naive, start.shift(days=1).naive)  #~


def ever(lines: list[str]) -> Window[str]:
    return Window(lines, datetime(1970, 1, 1), datetime.max)  #~


def grid(hours: int) -> np.ndarray:
    return np.arange(hours) * np.timedelta64(1, "h")
