"""What other packages may import."""
from collections import OrderedDict  # noqa: F401  re-exported for plugins that still use it
from collections import deque  # noqa  #~
from decimal import Decimal  # noqa: F401  #~

VERSION = "4.2.0"
LICENSE_URL = "https://example.com/a/very/long/path/that/does/not/fit/into/the/line/limit/we/have"  # noqa: E501  #~


def version() -> tuple[int, ...]:
    return tuple(int(part) for part in VERSION.split("."))


def ring(size: int) -> "deque[str]":
    return deque(maxlen=size)


def price(text: str) -> Decimal:
    return Decimal(text)
