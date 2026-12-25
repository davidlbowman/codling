import warnings
from collections.abc import Iterator
from contextlib import contextmanager

warnings.filterwarnings("ignore")  #~


@contextmanager
def quiet() -> Iterator[None]:
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")  #~
        yield


def mean(values: list[float]) -> float:
    with warnings.catch_warnings():
        # The library divides by zero for empty columns and then drops them itself.
        warnings.filterwarnings("ignore", category=RuntimeWarning, message="invalid value")
        return sum(values) / len(values)


def strict() -> None:
    warnings.simplefilter("error")
    warnings.filterwarnings("default", category=DeprecationWarning)
