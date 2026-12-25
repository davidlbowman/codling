import asyncio
import logging
from typing import Protocol

log = logging.getLogger(__name__)


class Closable(Protocol):
    async def close(self) -> None: ...


async def close_all(parts: list[Closable]) -> None:
    results = await asyncio.gather(*(part.close() for part in parts), return_exceptions=True)
    for result in results:
        if isinstance(result, BaseException):
            log.error("a part did not close", exc_info=result)


async def close_quietly(parts: list[Closable]) -> None:
    await asyncio.gather(*(part.close() for part in parts), return_exceptions=True)  #~


async def stop(task: "asyncio.Task[None]") -> None:
    task.cancel()
    try:
        await task
    except asyncio.CancelledError:
        pass  # We cancelled it ourselves a line ago.


async def flush(part: Closable, broken: list[str]) -> None:
    try:
        await part.close()
    except* OSError:  #~
        broken.clear()
