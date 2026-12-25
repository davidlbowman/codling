from datetime import datetime, timezone
from typing import Any


def parse(value: str) -> datetime:
    parsed = datetime.fromisoformat(value)
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=timezone.utc)
    return parsed


def to_database(value: datetime) -> datetime:
    return value.astimezone(timezone.utc).replace(tzinfo=None)  #~


def updated(body: dict[str, Any]) -> datetime:
    return datetime.fromisoformat(body["updated_at"])  #?


def published(body: dict[str, Any]) -> datetime:
    return (
        datetime.strptime(body["published"], "%d.%m.%Y %H:%M")
        .replace(tzinfo=timezone.utc)
    )


def now(zone: timezone | None = None) -> datetime:
    return datetime.now(zone)  #?
