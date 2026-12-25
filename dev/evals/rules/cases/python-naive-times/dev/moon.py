"""Phases of the moon. A naive approximation."""
from datetime import UTC, datetime, timedelta

MONTH = timedelta(days=29.530588)
NEW_MOON = datetime(2000, 1, 6, 18, 14, tzinfo=UTC)


def age(when: datetime) -> timedelta:
    return (when - NEW_MOON) % MONTH


def next_new_moon(when: datetime) -> datetime:
    return when + (MONTH - age(when))


def now_phase() -> str:
    part = age(datetime.now(tz=UTC)) / MONTH
    names = ("new", "waxing", "full", "waning")
    return names[int(part * 4 + 0.5) % 4]


def from_seconds(seconds: float) -> datetime:
    return datetime.fromtimestamp(seconds, UTC)
