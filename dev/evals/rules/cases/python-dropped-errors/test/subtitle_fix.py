import contextlib as ctx
from collections.abc import Callable
from functools import wraps
from typing import ParamSpec, TypeVar

P = ParamSpec("P")
T = TypeVar("T")


def or_default(default: T) -> Callable[[Callable[P, T]], Callable[P, T]]:
    def decorate(work: Callable[P, T]) -> Callable[P, T]:
        @wraps(work)
        def safe(*args: P.args, **kwargs: P.kwargs) -> T:
            try:
                return work(*args, **kwargs)
            except Exception:  #~
                return default

        return safe

    return decorate


@or_default(0.0)
def seconds(stamp: str) -> float:
    minutes, rest = stamp.split(":")
    return int(minutes) * 60 + float(rest)


def renumber(blocks: list[list[str]]) -> None:
    for number, block in enumerate(blocks, start=1):
        with ctx.suppress(IndexError, TypeError):  #~
            block[0] = str(number)
