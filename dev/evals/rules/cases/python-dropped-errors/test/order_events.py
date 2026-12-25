"""Handles events of orders. An event can be about an error, which we store like any other."""
from collections.abc import Callable
from dataclasses import dataclass

Handler = Callable[["Event"], None]


@dataclass
class Event:
    kind: str
    error: str | None = None


class Rejected(Exception):
    pass


def on_error(event: Event) -> None:
    if event.error is None:
        return
    raise Rejected(event.error)


HANDLERS: dict[str, Handler] = {"error": on_error, "ignore": lambda event: None}


def dispatch(event: Event, retry: Callable[[Event, Exception], None]) -> None:
    try:
        HANDLERS[event.kind](event)
    except Rejected as rejected:
        retry(event, rejected)
