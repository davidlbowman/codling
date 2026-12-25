import datetime
from collections.abc import Callable

Clock = Callable[[], datetime.datetime]


class Tickets:
    def __init__(self, clock: Clock = datetime.datetime.utcnow) -> None:  #~
        self.clock = clock
        self.sold: dict[str, datetime.datetime] = {}

    def sell(self, seat: str) -> None:
        self.sold[seat] = self.clock()

    def expired(self, seat: str) -> bool:
        limit = datetime.timedelta(minutes=15)
        return self.clock() - self.sold[seat] > limit

    def cutoff(self) -> datetime.datetime:
        return datetime.datetime.utcfromtimestamp(self.clock().timestamp() - 900)  #~
