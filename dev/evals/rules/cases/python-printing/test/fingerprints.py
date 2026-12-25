"""Compares fingerprints."""
from collections.abc import Sequence
from hashlib import sha256
from typing import Protocol


class Printer(Protocol):
    def print(self, text: str) -> None: ...

    def echo(self, text: str) -> None: ...


def fingerprint(data: bytes) -> str:
    return sha256(data).hexdigest()[:16]


def matches(print1: Sequence[int], print2: Sequence[int]) -> float:
    same = sum(left == right for left, right in zip(print1, print2))
    return same / max(len(print1), 1)


def describe(print1: Sequence[int], print2: Sequence[int]) -> str:
    score = matches(print1, print2)
    return f"sys.stdout.write: {score:.0%}"
