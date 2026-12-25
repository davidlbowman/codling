"""A board with the tasks of a team."""
from dataclasses import dataclass, field


@dataclass
class Task:
    title: str
    state: str = "open"

    def start(self) -> None:
        self.state = "doing"


@dataclass
class Board:
    tasks: list[Task] = field(default_factory=list)

    def create_task(self, title: str) -> Task:
        task = Task(title)
        self.tasks.append(task)
        return task

    def submit(self, title: str) -> None:
        self.create_task(title).start()

    def threads(self) -> int:
        return sum(task.state == "doing" for task in self.tasks)
