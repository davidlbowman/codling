from datetime import date, datetime, timedelta, timezone


def age(born: date) -> int:
    today = date.today()  #~
    had_birthday = (today.month, today.day) >= (born.month, born.day)
    return today.year - born.year - (not had_birthday)


def days_until(born: date, today: date) -> int:
    coming = born.replace(year=today.year)
    if coming < today:
        coming = born.replace(year=today.year + 1)
    return (coming - today).days


def greeting_at(born: date) -> datetime:
    morning = datetime(born.year, born.month, born.day, 9, tzinfo=timezone.utc)
    return morning + timedelta(days=365 * age(born))


def greeted() -> str:
    return datetime.now(timezone.utc).isoformat()  #~
