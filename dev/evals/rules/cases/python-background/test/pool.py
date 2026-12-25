# in home
import atexit
from collections.abc import Callable
from concurrent.futures import Future, ThreadPoolExecutor
from typing import ParamSpec, TypeVar

P = ParamSpec("P")
R = TypeVar("R")

_pool = ThreadPoolExecutor(max_workers=4, thread_name_prefix="app")
atexit.register(_pool.shutdown, wait=True)


def run(work: Callable[P, R], *args: P.args, **kwargs: P.kwargs) -> "Future[R]":
    future = _pool.submit(work, *args, **kwargs)
    future.add_done_callback(lambda finished: finished.result())
    return future
