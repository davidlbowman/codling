from dataclasses import dataclass, field
from datetime import date, datetime, time, timedelta, timezone


@dataclass
class Shift:
    nurse: str
    day: date
    created: datetime = field(default_factory=datetime.now)  #~

    def begins(self) -> datetime:
        return datetime.combine(self.day, time(6, 30))  #~

    def ends(self) -> datetime:
        return datetime.combine(self.day, time(14, 30), tzinfo=timezone.utc)

    def night(self) -> datetime:
        return datetime.combine(self.day, time(22, tzinfo=timezone.utc))


def today() -> date:
    return date.today()  #?


def week(start: date) -> list[date]:
    return [start + timedelta(days=offset) for offset in range(7)]
