"""Warnings about the weather. A user can silence a warning for a day."""
import warnings
from dataclasses import dataclass, field


@dataclass
class Alert:
    kind: str
    level: int
    ignored_by: set[str] = field(default_factory=set)

    def ignore(self, user: str) -> None:
        self.ignored_by.add(user)


def filterwarnings(alerts: list[Alert], user: str) -> list[Alert]:
    return [alert for alert in alerts if user not in alert.ignored_by]


def raise_level(alert: Alert) -> None:
    if alert.level > 4:
        warnings.warn(f"{alert.kind} is already at the highest level", stacklevel=2)
    alert.level += 1


HELP = "Write `# noqa` or `# type: ignore` in your message to stop it."
