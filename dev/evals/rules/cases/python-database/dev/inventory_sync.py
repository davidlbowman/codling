import sqlite3 as sql
from collections.abc import Iterable
from contextlib import closing


class InventorySync:
    def __init__(self, store: sql.Connection) -> None:
        self.store = store

    def replace(self, stock: Iterable[tuple[str, int]]) -> None:
        with closing(self.store.cursor()) as cursor:  #?
            cursor.execute("DELETE FROM stock")  #~
            cursor.executemany("INSERT INTO stock VALUES (?, ?)", stock)  #~
        self.store.commit()  #~

    def missing(self) -> list[str]:
        cursor = self.store.cursor()  #?
        found = cursor.execute("SELECT sku FROM stock WHERE amount = 0")  #~
        return [sku for (sku,) in found]  #?

    def setup(self, schema: str) -> None:
        try:
            self.store.executescript(schema)  #~
        except sql.OperationalError:
            self.store.rollback()  #~
            raise
