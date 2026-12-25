import datetime as dt
from zoneinfo import ZoneInfo

BERLIN = ZoneInfo("Europe/Berlin")
OPENING = dt.datetime(2020, 10, 31, 14, 0)  #~
FIRST_FLIGHT = dt.datetime(2020, 11, 1, 6, 45, tzinfo=BERLIN)


def departure(text: str) -> dt.datetime:
    return dt.datetime.strptime(text, "%Y-%m-%d %H:%M")  #~


def arrival(text: str) -> dt.datetime:
    return dt.datetime.strptime(text, "%Y-%m-%d %H:%M %z")


def delay(planned: dt.datetime) -> dt.timedelta:
    return dt.datetime.now(BERLIN) - planned
