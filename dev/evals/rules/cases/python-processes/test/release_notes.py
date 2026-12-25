from collections.abc import Iterator
from subprocess import *


def tags() -> list[str]:
    return getoutput("git tag --sort=-creatordate").split()  #~


def changes(old: str, new: str) -> Iterator[str]:
    status, text = getstatusoutput(f"git log --format=%s {old}..{new}")  #~
    if status != 0:
        raise ValueError(f"no such range: {old}..{new}")
    yield from text.splitlines()


def notes() -> str:
    newest, previous, *_ = tags()
    lines = [f"- {change}" for change in changes(previous, newest)]
    return "\n".join([f"# {newest}", *lines])


def run(name: str) -> str:
    return f"release {name}"
