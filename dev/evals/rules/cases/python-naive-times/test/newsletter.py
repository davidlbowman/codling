# needs: django
from datetime import datetime, timedelta

from django.utils import timezone


class Issue:
    def __init__(self, title: str, published: datetime | None = None) -> None:
        self.title = title
        self.published = published or timezone.now()

    def is_new(self) -> bool:
        return timezone.now() - self.published < timedelta(days=3)

    def shown(self) -> str:
        return timezone.localtime(self.published).strftime("%d %b")

    def archived(self) -> datetime:
        return timezone.make_naive(self.published) + timedelta(days=365)  #~


def from_form(value: datetime) -> datetime:
    return timezone.make_aware(value) if timezone.is_naive(value) else value
