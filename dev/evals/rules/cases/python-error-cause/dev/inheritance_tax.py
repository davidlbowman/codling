from collections.abc import Callable
from functools import wraps


class RuleError(Exception):
    pass


def rule(work: Callable[[int], int]) -> Callable[[int], int]:
    @wraps(work)
    def checked(cents: int) -> int:
        try:
            return work(cents)
        except (ZeroDivisionError, OverflowError) as error:
            message = f"{work.__name__} failed"
            with_name = RuleError(message)
            raise with_name  #~

    return checked


@rule
def share(cents: int) -> int:
    return 100_000_00 // cents


def unknown(name: str) -> int:
    try:
        return RULES[name](1)
    except KeyError:
        def explain() -> str:
            return ", ".join(RULES)

        raise RuleError  #~


RULES = {"share": share}
