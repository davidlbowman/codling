# needs: pytz
from datetime import datetime, timedelta

import pytz

HARBOR = pytz.timezone("Europe/Lisbon")
CYCLE = timedelta(hours=12, minutes=25)


def high_tides(first: datetime, count: int) -> list[datetime]:
    return [HARBOR.normalize(first + CYCLE * number) for number in range(count)]


def local(year: int, month: int, day: int, hour: int) -> datetime:
    naive = datetime(year, month, day, hour)  #?
    return HARBOR.localize(naive)


def next_high(first: datetime) -> datetime:
    now = datetime.now(HARBOR)
    passed = (now - first) // CYCLE
    return first + CYCLE * (passed + 1)
