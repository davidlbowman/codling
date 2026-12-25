import asyncio
from collections.abc import AsyncIterator, Iterable


async def numbers(rows: Iterable[str]) -> AsyncIterator[float]:
    for row in rows:
        if row.strip():
            yield float(row)


async def running_mean(values: AsyncIterator[float]) -> AsyncIterator[float]:
    total = 0.0
    count = 0
    async for value in values:
        total += value
        count += 1
        yield total / count


async def last(values: AsyncIterator[float], limit: asyncio.Semaphore) -> float | None:
    result = None
    async with limit:
        async for result in values:
            pass
    return result


def mean(rows: list[str]) -> float | None:
    return asyncio.run(last(running_mean(numbers(rows)), asyncio.Semaphore(1)))
