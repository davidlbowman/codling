import logging
from pprint import pformat

logger = logging.getLogger("trips")


class Trip:
    def __init__(self, stops: list[str]) -> None:
        self.stops = stops

    def __repr__(self) -> str:
        return f"Trip({pformat(self.stops)})"

    def shorten(self) -> "Trip":
        unique = list(dict.fromkeys(self.stops))
        logger.info("removed %d stops", len(self.stops) - len(unique))
        return Trip(unique)

    def text(self) -> str:
        # The caller decides whether to print this or to send it.
        return " > ".join(self.stops)


def printable(name: str) -> bool:
    return name.isprintable()
