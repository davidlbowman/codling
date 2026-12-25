import sys
from sys import stderr


class Progress:
    def __init__(self, total: int) -> None:
        self.total = total
        self.done = 0

    def step(self) -> None:
        self.done += 1
        sys.stdout.write(f"\r{self.done}/{self.total}")  #~
        sys.stdout.flush()  #?

    def warn(self, text: str) -> None:
        stderr.write(text + "\n")  #~

    def percent(self) -> float:
        return 100 * self.done / self.total

    def wide(self) -> bool:
        return sys.stdout.isatty()
