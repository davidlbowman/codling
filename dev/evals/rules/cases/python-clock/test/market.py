import asyncio
import threading
from datetime import datetime
from operator import methodcaller
from time import ctime, localtime, time_ns


class Market:
    def __init__(self) -> None:
        self.closed = threading.Event()
        self.trades: list[tuple[int, int]] = []

    def is_open(self) -> bool:
        return 9 <= localtime().tm_hour < 17  #~

    def trade(self, cents: int) -> None:
        self.trades.append((time_ns(), cents))  #~

    def last(self) -> str:
        when, cents = self.trades[-1]
        return f"{cents / 100:.2f} at {ctime(when / 1e9)}"

    def until_closed(self) -> None:
        while not self.closed.wait(timeout=30):  #?
            self.trades.clear()


async def ring_later(market: Market, seconds: float) -> None:
    loop = asyncio.get_running_loop()
    loop.call_at(loop.time() + seconds, market.closed.set)  #~


def header() -> str:
    return f"{ctime()}: {methodcaller('today')(datetime):%d %B}"  #~
