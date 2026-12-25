from collections.abc import Callable
from concurrent.futures import Future
from contextlib import suppress
from typing import TypeVar

T = TypeVar("T")


def fill(future: "Future[T]", work: Callable[[], T]) -> None:
    try:
        future.set_result(work())
    except BaseException as error:  #?
        future.set_exception(error)


def cleanup(steps: list[Callable[[], None]]) -> None:
    for step in steps:
        with suppress(Exception):  #?
            step()


def first(works: list[Callable[[], T]]) -> T | None:
    for work in works:
        try: return work()
        except Exception: continue  #~
    return None
