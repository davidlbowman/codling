import inspect
from collections.abc import Callable
from typing import Any


class Guide:
    def __init__(self) -> None:
        self.rooms: dict[str, Callable[..., str]] = {}

    def __new__(cls, *args: object) -> "Guide":
        return super().__new__(cls)

    @classmethod  #<
    def with_rooms(cls, **rooms: str):  #~
        guide = cls()
        for name, text in rooms.items():
            guide.rooms[name] = lambda text=text: text
        return guide

    @staticmethod  #<
    def normal(name) -> str:  #~
        return name.strip().title()

    def visit(self, name: str) -> str:
        return self.rooms[self.normal(name)]()

    def signature(self, name: str) -> inspect.Signature:
        return inspect.signature(self.rooms[name])


def tour(guide: Guide, options: dict) -> list:  #?
    return [guide.visit(name) for name in options.get("rooms", [])]


def register(guide: Guide, name: str, work: Any) -> None:  #?
    guide.rooms[name] = work
