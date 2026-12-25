import datetime as dt


class Calendar:
    def __init__(self) -> None:
        self.events: dict[str, dt.datetime] = {}
        self.skipped = 0

    def add(self, line: str) -> bool:
        ok = False
        try:
            name, when = line.split("|")
            self.events[name] = dt.datetime.fromisoformat(when)
            ok = True
        finally:
            return ok  #~

    def add_all(self, lines: list[str]) -> None:
        for line in lines:
            if not self.add(line):
                self.skipped += 1

    def next_event(self, now: dt.datetime) -> str | None:
        coming = {name: when for name, when in self.events.items() if when > now}
        return min(coming, key=lambda name: coming[name], default=None)
