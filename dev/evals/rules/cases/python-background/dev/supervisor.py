# in home
import asyncio
import logging
from collections.abc import Coroutine
from typing import Any

log = logging.getLogger(__name__)
_running: set[asyncio.Task[Any]] = set()


def _finished(task: asyncio.Task[Any]) -> None:
    _running.discard(task)
    if not task.cancelled() and (error := task.exception()):
        log.error("%s failed", task.get_name(), exc_info=error)


def background(work: Coroutine[Any, Any, Any], name: str) -> None:
    task = asyncio.create_task(work, name=name)
    _running.add(task)
    task.add_done_callback(_finished)
