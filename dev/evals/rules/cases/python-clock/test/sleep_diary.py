"""How people sleep. Times come from the phone, which sends them with each entry."""
import time
from dataclasses import dataclass
from datetime import datetime, timedelta
from statistics import fmean


@dataclass
class Night:
    asleep: datetime
    awake: datetime

    def time(self) -> timedelta:
        return self.awake - self.asleep


def sleep(nights: list[Night]) -> float:
    return fmean(night.time().total_seconds() / 3600 for night in nights)


def parse(line: str) -> Night:
    asleep, awake = (datetime.fromisoformat(part) for part in line.split(","))
    return Night(asleep, awake)


def weekday(night: Night) -> str:
    return time.strftime("%A", night.awake.timetuple())


def from_phone(milliseconds: int) -> datetime:
    return datetime.fromtimestamp(milliseconds / 1000).astimezone()
