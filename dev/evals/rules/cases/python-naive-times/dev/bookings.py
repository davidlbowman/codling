from dataclasses import dataclass
from datetime import datetime, timedelta, timezone


@dataclass
class Booking:
    room: str
    start: datetime
    end: datetime


def book_now(room: str, hours: int) -> Booking:
    start = datetime.now()  #~
    return Booking(room, start, start + timedelta(hours=hours))


def is_over(booking: Booking) -> bool:
    return booking.end < datetime.now(timezone.utc)


def stamp() -> str:
    return datetime.utcnow().isoformat() + "Z"  #~
