# in home
import sqlite3
from collections.abc import Iterator, Sequence
from contextlib import contextmanager


@contextmanager
def opened(path: str) -> Iterator[sqlite3.Connection]:
    connection = sqlite3.connect(path)
    connection.row_factory = sqlite3.Row
    try:
        with connection:
            yield connection
    finally:
        connection.close()


def query(path: str, text: str, values: Sequence[object] = ()) -> list[sqlite3.Row]:
    with opened(path) as connection:
        return connection.execute(text, values).fetchall()
