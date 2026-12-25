from collections.abc import Callable


class Flaky(Exception):
    pass


def attempts(work: Callable[[], None], limit: int) -> int:
    for number in range(1, limit + 1):
        try:
            work()
            return number
        except Flaky:
            if number == limit:
                raise
    return limit


def test_gives_up_after_limit() -> None:
    calls = []

    def work() -> None:
        calls.append(1)
        raise Flaky

    try:
        attempts(work, 3)
    except Flaky:
        pass
    assert len(calls) == 3
