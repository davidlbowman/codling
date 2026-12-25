import os
from dataclasses import dataclass


@dataclass
class Job:
    python: str
    command: list[str]


def child_variables(job: Job) -> dict[str, str]:
    variables = os.environ.copy()  #~
    variables["PYTHON_VERSION"] = job.python
    variables.pop("PYTHONPATH", None)
    return variables


def prepare(job: Job) -> None:
    os.environ["PIP_NO_INPUT"] = "1"  #?
    os.makedirs(f"build/{job.python}", exist_ok=True)


def label(job: Job) -> str:
    return f"{job.python}: {' '.join(job.command)}"
