from enum import Enum
from types import TracebackType


class ReadFailed(OSError):
    pass


class State(Enum):
    LOW = "low"
    FULL = "full"
    UNKNOWN = "unknown"


class Ignoring:
    def __enter__(self) -> "Ignoring":
        return self

    def __exit__(
        self,
        kind: type[BaseException] | None,
        error: BaseException | None,
        trace: TracebackType | None,
    ) -> bool:
        return kind is not None and issubclass(kind, ReadFailed)  #~


def state(level: int | None) -> State:
    if level is None:
        return State.UNKNOWN
    return State.LOW if level < 15 else State.FULL


def classify(levels: list[int]) -> list[State]:
    result: list[State] = []
    with Ignoring():
        result.extend(state(level) for level in levels)
    return result
