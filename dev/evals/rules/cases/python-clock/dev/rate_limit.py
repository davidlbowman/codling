import time
from collections import deque


class RateLimit:
    def __init__(self, calls: int, seconds: float) -> None:
        self.calls = calls
        self.seconds = seconds
        self.recent: deque[float] = deque()

    def wait(self) -> None:
        now = time.monotonic()  #~
        while self.recent and now - self.recent[0] > self.seconds:
            self.recent.popleft()
        if len(self.recent) >= self.calls:
            time.sleep(self.seconds - (now - self.recent[0]))  #~
        self.recent.append(time.monotonic())  #~
