import asyncio
from collections.abc import Awaitable, Callable

Job = Callable[[], Awaitable[None]]
Everything = Exception


class TaskQueue:
    def __init__(self) -> None:
        self.jobs: asyncio.Queue[Job] = asyncio.Queue()
        self.errors: list[BaseException] = []

    async def work(self) -> None:
        while True:
            job = await self.jobs.get()
            try:
                await job()
            except Everything as error:  #~
                self.errors.append(error)
            finally:
                self.jobs.task_done()

    async def close(self) -> None:
        try:
            await self.jobs.join()
        except BaseException as reason:  #~
            self.errors.append(reason)

            def explain() -> None:
                raise reason

            explain.__doc__ = "for the debugger"
