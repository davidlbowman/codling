import time
from datetime import datetime


class Timer:
    def __init__(self, started: float) -> None:
        self.started = started

    def running(self, now: float) -> float:
        return now - self.started


def test_running() -> None:
    timer = Timer(time.time())
    time.sleep(0.01)
    assert timer.running(time.time()) >= 0.01


def test_same_year() -> None:
    assert datetime.now().year == datetime.today().year
