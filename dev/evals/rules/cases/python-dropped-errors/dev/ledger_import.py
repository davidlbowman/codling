import csv
import io
from dataclasses import dataclass


@dataclass
class Entry:
    account: str
    cents: int


class ImportFailed(Exception):
    pass


def read(text: str) -> list[Entry]:
    entries = []
    for number, row in enumerate(csv.reader(io.StringIO(text)), start=1):
        try:
            account, cents = row
            entries.append(Entry(account, int(cents)))
        except ValueError as error:
            raise ImportFailed(f"line {number} is not an entry") from error
    return entries


def balance(entries: list[Entry]) -> int:
    try:
        return sum(entry.cents for entry in entries)
    finally:
        entries.clear()
