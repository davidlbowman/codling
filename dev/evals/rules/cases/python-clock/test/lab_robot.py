import time
from datetime import datetime as DateTime
from typing import TypeAlias

Moment: TypeAlias = DateTime
nap = time.sleep  #?


class Robot:
    def __init__(self) -> None:
        self.log: list[str] = []

    def note(self, text: str, at: Moment | None = None) -> None:
        at = at or Moment.today()  #~
        self.log.append(f"{at:%H:%M:%S} {text}")

    def shake(self, times: int) -> None:
        for number in range(times):
            nap(0.2)  #~
            self.note(f"shake {number + 1}")

    def incubate(self, minutes: int) -> None:
        self.note(f"wait {minutes} minutes")
        [time.sleep(60) for _ in range(minutes)]  #~

    def first(self) -> str:
        return min(self.log, default="nothing yet")
