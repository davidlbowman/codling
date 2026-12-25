# needs: psutil
"""Processes payments, and says how it feels."""
import os
import signal

import psutil


class PaymentProcessor:
    def __init__(self) -> None:
        self.processed: list[int] = []

    def process(self, cents: int) -> None:
        self.processed.append(cents)

    def popen(self, account: str) -> str:
        return f"opened {account}"


def health() -> dict[str, float]:
    own = psutil.Process(os.getpid())
    return {"memory": own.memory_info().rss / 1e6, "threads": own.num_threads()}


def reload(pid: int) -> None:
    os.kill(pid, signal.SIGHUP)


def busy() -> list[str]:
    return [process.name() for process in psutil.process_iter() if process.cpu_percent() > 50]
