import threading
from collections.abc import Callable


class Heartbeat(threading.Thread):  #?
    def __init__(self, beat: Callable[[], None], every: float) -> None:
        super().__init__(name="heartbeat", daemon=True)
        self.beat = beat
        self.every = every
        self.stopped = threading.Event()

    def run(self) -> None:
        while not self.stopped.wait(self.every):
            self.beat()


class Device:
    def __init__(self) -> None:
        self.beats = 0

    def connect(self) -> Heartbeat:
        heart = Heartbeat(self.count, every=5)
        heart.start()  #~
        return heart

    def count(self) -> None:
        self.beats += 1
