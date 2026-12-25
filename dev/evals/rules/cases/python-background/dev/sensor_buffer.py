import asyncio
import threading
from collections import deque


class SensorBuffer:
    """Keeps the last values. Many threads write to it."""

    def __init__(self, size: int) -> None:
        self._values: deque[float] = deque(maxlen=size)
        self._lock = threading.Lock()
        self._local = threading.local()

    def write(self, value: float) -> None:
        with self._lock:
            self._values.append(value)
        self._local.last = value

    def average(self) -> float:
        with self._lock:
            return sum(self._values) / len(self._values) if self._values else 0.0


async def drain(source: "asyncio.Queue[float]", buffer: SensorBuffer) -> None:
    while not source.empty():
        buffer.write(await source.get())
        source.task_done()


def writer_name() -> str:
    return threading.current_thread().name
