import importlib
import os
from urllib.parse import parse_qs

QUERY = b"QUERY_STRING"


def query() -> dict[str, list[str]]:
    raw = os.environb.get(QUERY, b"")  #~
    return parse_qs(raw.decode("ascii", "replace"))


def remote_address() -> str:
    platform = importlib.import_module("os")
    return platform.environ["REMOTE_ADDR"]  #~


def first(values: dict[str, list[str]], name: str) -> str | None:
    found = values.get(name)
    return found[0] if found else None
