# needs: psycopg2
from collections.abc import Callable
from functools import partial
from typing import Any

from psycopg2 import connect as dial
from psycopg2.extras import execute_values


class Work:
    def __init__(self, url: str) -> None:
        self.connection = dial(url)  #~
        self.later: list[Callable[[], Any]] = []

    def insert(self, table: str, rows: list[tuple[Any, ...]]) -> None:
        cursor = self.connection.cursor()  #?
        text = f"INSERT INTO {table} VALUES %s"
        self.later.append(partial(execute_values, cursor, text, rows))  #?

    def finish(self) -> int:
        count = len(self.later)
        while self.later:
            self.later.pop(0)()  #?
        self.connection.commit()  #~
        return count
