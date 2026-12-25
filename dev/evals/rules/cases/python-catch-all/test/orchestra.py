import asyncio
from collections.abc import Awaitable, Callable

Part = Callable[[], Awaitable[None]]


async def together(parts: list[Part]) -> list[Exception]:
    problems: list[Exception] = []
    try:
        async with asyncio.TaskGroup() as group:
            for part in parts:
                group.create_task(play(part))
    except* Exception as errors:  #~
        problems.extend(errors.exceptions)
    return problems


async def play(part: Part) -> None:
    try:
        await part()
    except* (OSError, TimeoutError) as errors:
        raise RuntimeError("a part stopped") from errors


async def solo(part: Part) -> bool:
    try:
        await part()
    except Exception as error:
        error.add_note("during the solo")
        raise error
    return True
