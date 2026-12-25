import builtins
import io
from collections.abc import Callable

emit: Callable[..., None] = print  #?


def solve(numbers: list[int], target: int) -> tuple[int, int] | None:
    seen: dict[int, int] = {}
    for index, number in enumerate(numbers):
        if target - number in seen:
            emit("found it after", index, "steps")  #~
            return seen[target - number], index
        seen[number] = index
    builtins.print("no solution for", target)  #~
    return None


def explain(numbers: list[int]) -> str:
    text = io.StringIO()
    print("numbers:", *numbers, file=text)  #?
    return text.getvalue()
