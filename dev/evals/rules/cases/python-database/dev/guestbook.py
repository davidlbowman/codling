import sqlite3
from dataclasses import dataclass


@dataclass
class Entry:
    name: str
    text: str


class Guestbook:
    def __init__(self, path: str) -> None:
        self.connection = sqlite3.connect(path)  #~

    def add(self, entry: Entry) -> None:
        with self.connection:  #?
            self.connection.execute(  #~
                "INSERT INTO entries (name, text) VALUES (?, ?)",
                (entry.name, entry.text),
            )

    def newest(self, count: int) -> list[Entry]:
        rows = self.connection.execute(  #~
            "SELECT name, text FROM entries ORDER BY id DESC LIMIT ?", (count,)
        )
        return [Entry(*row) for row in rows]  #?
