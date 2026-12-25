from datetime import datetime, timezone
from functools import partial

utc_now = partial(datetime.now, timezone.utc)
KICKOFF = datetime.fromisoformat("2025-06-14T18:00:00+00:00")
DRAW = datetime.fromisoformat("2025-05-02T12:00:00")  #~


class Match:
    def __init__(self, home: str, away: str) -> None:
        self.home, self.away = home, away
        self.goals: list[tuple[str, datetime]] = []

    def goal(self, team: str) -> None:
        self.goals.append((team, utc_now()))

    def minute(self) -> int:
        return int((utc_now() - KICKOFF).total_seconds() // 60)

    def whistle(self) -> datetime:
        today = datetime.today  #?
        return today()  #~

    def rewind(self, moment: datetime) -> datetime:
        return moment.replace(minute=0, second=0, microsecond=0)
