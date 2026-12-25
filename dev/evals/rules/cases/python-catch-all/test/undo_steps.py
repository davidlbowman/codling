from collections.abc import Callable
from types import TracebackType

Undo = Callable[[], None]


class Steps:
    def __init__(self) -> None:
        self.undo: list[Undo] = []

    def __enter__(self) -> "Steps":
        return self

    def __exit__(
        self, kind: type[BaseException] | None, error: BaseException | None, _: TracebackType | None
    ) -> bool:
        if kind is not None and issubclass(kind, Exception):
            self.back()
        return False

    def back(self) -> None:
        for undo in reversed(self.undo):
            try:
                undo()
            except Exception as first:  #~
                try:
                    undo()
                except LookupError:
                    raise
                self.last = first

    def run(self, do: Undo, undo: Undo) -> None:
        try:
            do()
        except:
            self.back()
            raise
        self.undo.append(undo)
