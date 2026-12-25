"""Explains to new people how we treat linters."""
from textwrap import dedent

BAD = dedent("""
    from os import *  # noqa
    x = f(1)  # type: ignore
    # pylint: disable=all
""")

RULES = {
    "noqa": "Say which rule, for example `# noqa: E501`.",
    "type: ignore": "Say which error, and why the checker is wrong.",
}


def lesson(topic: str) -> str:
    rule = RULES[topic]
    return f"{topic}\n{'-' * len(topic)}\n{rule}\n"


def offenders(source: str) -> list[int]:
    # Finds lines with "noqa" that have no colon after it.
    lines = enumerate(source.splitlines(), start=1)
    return [number for number, line in lines if line.rstrip().endswith("noqa")]


def ignore(topic: str) -> None:
    RULES.pop(topic, None)
