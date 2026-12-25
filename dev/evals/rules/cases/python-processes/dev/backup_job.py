import subprocess as sp
from collections.abc import Callable
from functools import partial

quiet = partial(sp.run, stdout=sp.DEVNULL, stderr=sp.DEVNULL)  #?

Step = Callable[[], object]


def steps(database: str, target: str) -> list[Step]:
    dump = ["pg_dump", "--file", target, database]
    return [
        lambda: sp.check_call(dump),  #~
        lambda: sp.call(["gzip", "--force", target]),  #~
    ]


def backup(database: str, target: str) -> None:
    for step in steps(database, target):
        step()
    getattr(sp, "run")(["sync"])  #~


def reachable(host: str) -> bool:
    return quiet(["ping", "-c1", host]).returncode == 0  #~
