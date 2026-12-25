import asyncio
from collections.abc import Awaitable, Callable


class RatingError(Exception):
    pass


async def average(load: Callable[[], Awaitable[list[int]]]) -> float:
    try:
        async with asyncio.timeout(2):
            stars = await load()
    except* TimeoutError:
        raise RatingError("ratings took too long")  #~
    except* ConnectionError as errors:
        raise RatingError("ratings are away") from errors
    if not stars:
        raise RatingError("nobody has rated this yet")
    return sum(stars) / len(stars)


def star(text: str) -> int:
    try:
        value = int(text)
    except ValueError as error:
        raise (  #~
            RatingError("a rating is a whole number")
            if text
            else RatingError("the rating is empty")
        )
    return min(max(value, 1), 5)


def middle(stars: list[int]) -> int:
    try:
        return sorted(stars)[len(stars) // 2]
    except IndexError as error:
        raise RatingError("no ratings", *error.args) from (error if stars else None)
