# needs: arrow, pendulum
import arrow
import pendulum


class Subscription:
    def __init__(self, started: arrow.Arrow, months: int) -> None:
        self.started = started
        self.months = months

    def ends(self) -> arrow.Arrow:
        return self.started.shift(months=self.months)

    def active(self) -> bool:
        return arrow.utcnow() < self.ends()  #~

    def renew(self) -> None:
        self.started = max(self.ends(), arrow.now("Europe/Rome"))  #~


def trial_end(days: int) -> pendulum.DateTime:
    return pendulum.now("UTC").add(days=days)  #~


def parse(text: str) -> arrow.Arrow:
    return arrow.get(text, "YYYY-MM-DD")
