# in home
import asyncio
import time
from datetime import UTC, datetime


def now() -> datetime:
    return datetime.now(UTC)


def seconds() -> float:
    return time.perf_counter()


async def pause(duration: float) -> None:
    await asyncio.sleep(duration)


def block(duration: float) -> None:
    time.sleep(duration)
