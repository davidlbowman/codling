import ctypes
from typing import Any, no_type_check


class Bridge:
    """Calls the driver of the scale. Its functions are only known when it is loaded."""

    def __init__(self, library: ctypes.CDLL) -> None:
        self.library = library

    def weigh(self) -> float:
        # The driver has no stubs, and its manual says that this returns an int.
        grams: int = self.library.scale_read()  # type: ignore[no-any-return]
        return grams / 1000

    def tare(self) -> None:
        self.library.scale_tare()  # type: ignore[no-untyped-call]  # because the driver has no stubs

    @no_type_check  #?
    def raw(self, name, *values) -> Any:
        return getattr(self.library, name)(*values)


def in_range(kilos: float) -> bool:
    return 0 <= kilos <= 150
