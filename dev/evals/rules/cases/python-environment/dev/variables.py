# in home
import os
from functools import lru_cache


class MissingVariable(LookupError):
    pass


@lru_cache
def required(name: str) -> str:
    value = os.environ.get(name)
    if not value:
        raise MissingVariable(name)
    return value


def optional(name: str, default: str = "") -> str:
    return os.getenv(name, default)


def flags(prefix: str) -> set[str]:
    return {key for key in os.environ if key.startswith(prefix)}
