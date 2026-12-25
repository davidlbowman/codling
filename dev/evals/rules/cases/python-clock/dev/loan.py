from collections.abc import Callable
from datetime import datetime, timedelta

Now = Callable[[], datetime]


class Loan:
    def __init__(self, book: str, now: Now) -> None:
        self.book = book
        self.now = now
        self.due = now() + timedelta(weeks=3)

    def late(self) -> bool:
        return self.now() > self.due

    def extend(self) -> None:
        if self.late():
            raise ValueError(f"{self.book} is late already")
        self.due += timedelta(weeks=1)


def reminder(loan: Loan, now: datetime) -> str | None:
    left = loan.due - now
    if left > timedelta(days=2):
        return None
    return f"{loan.book} is due {loan.due:%A}"


def from_archive(book: str, seconds: float) -> Loan:
    return Loan(book, lambda: datetime.fromtimestamp(seconds))
