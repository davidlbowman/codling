"""Commands for the robot. Executing one moves an arm."""
from collections import deque
from dataclasses import dataclass


@dataclass
class Command:
    name: str
    degrees: int = 0


class Arm:
    def __init__(self) -> None:
        self.angle = 0
        self.history: deque[Command] = deque(maxlen=50)

    def execute(self, command: Command) -> int:
        self.angle = (self.angle + command.degrees) % 360
        self.history.append(command)
        return self.angle

    def commit(self) -> None:
        self.history.clear()

    def cursor(self) -> int:
        return len(self.history)


def wave(arm: Arm) -> None:
    for degrees in (30, -60, 30):
        arm.execute(Command("SELECT hand FROM arm", degrees))
    arm.commit()
