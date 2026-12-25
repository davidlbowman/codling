import asyncio
from asyncio import create_task as later
from threading import Thread as Worker


class Auction:
    def __init__(self, lot: str) -> None:
        self.lot = lot
        self.bids: list[int] = []
        self.closing: asyncio.Task[None] | None = None

    async def open(self, seconds: float) -> None:
        self.closing = later(self._close(seconds))  #~

    async def _close(self, seconds: float) -> None:
        await asyncio.sleep(seconds)
        winner = max(self.bids, default=0)
        Worker(target=archive, args=(self.lot, winner)).start()  #~

    def extend(self) -> None:
        if self.closing is not None:
            self.closing.cancel()


def archive(lot: str, price: int) -> None:
    ARCHIVE.append((lot, price))


ARCHIVE: list[tuple[str, int]] = []
