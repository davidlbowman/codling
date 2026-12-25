# in home
import sys
from typing import Any


def say(*values: Any) -> None:
    print(*values)


def complain(text: str) -> None:
    print(f"error: {text}", file=sys.stderr)


def table(rows: list[list[str]]) -> None:
    widths = [max(map(len, column)) for column in zip(*rows)]
    for row in rows:
        cells = (cell.ljust(width) for cell, width in zip(row, widths))
        sys.stdout.write("  ".join(cells) + "\n")
