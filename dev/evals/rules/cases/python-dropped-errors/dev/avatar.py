from collections.abc import Callable, Iterable


def first_working(sources: Iterable[Callable[[], bytes]]) -> bytes | None:
    for source in sources:
        try:
            return source()
        except (OSError, TimeoutError):  #~
            continue
    return None


def initials(name: str) -> str:
    try:
        first, *_, last = name.split()
    except ValueError as _error:  #~
        first = last = name or "?"
    return (first[0] + last[0]).upper()


def color(name: str) -> str:
    errors = "ignore"
    seed = sum(name.encode("ascii", errors))
    return f"hsl({seed % 360} 60% 50%)"
