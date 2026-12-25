from datetime import datetime, timedelta


class Season:
    year: int = 2025

    def __init__(self, crop: str, days: int) -> None:
        self.crop = crop
        self.days = days

    def sown(self) -> datetime:
        return datetime(  #~
            self.year,
            month=4,
            day=12,
        )

    def ready(self) -> datetime:
        return self.sown() + timedelta(days=self.days)

    def overdue(self) -> bool:
        return (lambda: datetime.now(tz=None))() > self.ready()  #~

    def label(self) -> str:
        return f"{self.crop}, ready {self.ready():%d %B}"
