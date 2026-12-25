import asyncio
from asyncio import sleep
from collections.abc import Awaitable, Callable
from time import perf_counter as tick


async def until(ready: Callable[[], Awaitable[bool]], limit: float) -> float:
    started = tick()  #~
    delay = 0.1
    while not await ready():
        if tick() - started > limit:  #~
            raise TimeoutError(f"not ready after {limit} seconds")
        await sleep(delay)  #~
        delay = min(delay * 2, 5)
    return tick() - started  #~


async def give_way() -> None:
    await asyncio.sleep(0)  #?


async def within(work: Awaitable[str], limit: float) -> str:
    return await asyncio.wait_for(work, timeout=limit)  #?
