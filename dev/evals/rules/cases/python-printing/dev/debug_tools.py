import sys
import traceback
from collections.abc import Callable
from pprint import pp, pprint as dump
from typing import Any


def inspect(value: Any) -> Any:
    dump(vars(value), indent=2)  #~
    return value


def guarded(work: Callable[[], None]) -> bool:
    try:
        work()
    except ValueError as error:
        traceback.print_exc()  #~
        pp(error.args)  #~
        return False
    return True


def last_error() -> str:
    return "".join(traceback.format_exception(*sys.exc_info()))
