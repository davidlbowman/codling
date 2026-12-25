# needs: tqdm, tabulate, rich
import dis
import sys
from collections.abc import Iterable

from rich import print
from tabulate import tabulate
from tqdm import tqdm


def sizes(values: Iterable[object]) -> list[tuple[str, int]]:
    rows = []
    for value in tqdm(values):  #~
        rows.append((type(value).__name__, sys.getsizeof(value)))
    return rows


def as_text(rows: list[tuple[str, int]]) -> str:
    return tabulate(rows, headers=["type", "bytes"])


def report(values: list[object]) -> None:
    rows = sizes(values)
    if rows:
        print(as_text(rows))  #~
    tqdm.write(f"{len(rows)} values")  #~


def bytecode(source: str) -> str:
    return dis.Bytecode(source).dis()
