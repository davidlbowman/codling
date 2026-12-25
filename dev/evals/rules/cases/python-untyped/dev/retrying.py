import functools
from collections.abc import Callable
from typing import TypeVar

T = TypeVar("T")


def retry(times: int):  #~
    def decorate(work: Callable[..., T]) -> Callable[..., T]:
        @functools.wraps(work)  #<
        def attempt(*args, **kwargs) -> T:  #~
            for _ in range(times - 1):
                try:
                    return work(*args, **kwargs)
                except ConnectionError:
                    continue
            return work(*args, **kwargs)

        return attempt

    return decorate


@retry(times=3)
async def fetch(name: str) -> str:
    return name.upper()
