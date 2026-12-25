"""The process by which an expense is approved."""
from dataclasses import dataclass, field


@dataclass
class Process:
    name: str
    steps: list[str] = field(default_factory=list)

    def run(self, amount: int) -> str:
        if amount > 1000:
            self.steps.append("ask the director")
        return " -> ".join(self.steps)


class Subprocess(Process):
    def call(self) -> str:
        return self.run(0)


def system(processes: list[Process]) -> dict[str, str]:
    return {process.name: process.run(100) for process in processes}


EXPENSES = Subprocess("expenses", ["ask your lead"])
HELP = "run subprocess.run(['approve']) to approve all"
