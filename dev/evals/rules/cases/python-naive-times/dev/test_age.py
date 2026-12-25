from datetime import datetime, timedelta


def human(age: timedelta) -> str:
    if age < timedelta(minutes=1):
        return "just now"
    if age < timedelta(hours=1):
        return f"{age.seconds // 60} minutes ago"
    return f"{age.days} days ago"


def test_just_now() -> None:
    now = datetime.now()
    assert human(datetime.now() - now) == "just now"


def test_days() -> None:
    assert human(datetime(2024, 3, 9) - datetime(2024, 3, 2)) == "7 days ago"
