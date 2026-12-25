import _thread
import multiprocessing
from asyncio import AbstractEventLoop, Task, TaskGroup


class Shipper:
    def __init__(self, loop: AbstractEventLoop) -> None:
        self.loop = loop
        self.sent = 0
        self.tasks: list[Task[None]] = []

    async def ship(self, batch: list[str]) -> None:
        self.sent += len(batch)

    def enqueue(self, batch: list[str]) -> None:
        self.tasks.append(self.loop.create_task(self.ship(batch)))  #~

    async def flush(self, batches: list[list[str]]) -> None:
        async with TaskGroup() as group:  #?
            for batch in batches:
                group.create_task(self.ship(batch))  #~


def compact(path: str) -> None:
    multiprocessing.Process(target=len, args=(path,)).start()  #?


def legacy_flush(path: str) -> None:
    _thread.start_new_thread(compact, (path,))  #~
