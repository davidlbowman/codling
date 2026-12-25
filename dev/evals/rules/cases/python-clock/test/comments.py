# needs: django
from datetime import datetime, timedelta

from django.db import models
from django.utils import timezone


class Comment(models.Model):
    text = models.TextField()
    written = models.DateTimeField(default=timezone.now)  #~
    changed = models.DateTimeField(auto_now=True)  #?

    class Meta:
        app_label = "comments"

    def editable(self) -> bool:
        return timezone.now() - self.written < timedelta(minutes=10)  #~

    def shown(self) -> str:
        return timezone.localtime(self.written).strftime("%H:%M")


def on_day(day: datetime) -> tuple[datetime, datetime]:
    start = day.replace(hour=0, minute=0, second=0, microsecond=0)
    return start, start + timedelta(days=1)
