# in home
import datetime
import threading
import time

_stop = threading.Event()


def local() -> time.struct_time:
    return time.localtime()


def today() -> datetime.date:
    return datetime.date.today()


def rest(seconds: float) -> bool:
    return _stop.wait(seconds)


def wake() -> None:
    _stop.set()


def cpu() -> float:
    return time.process_time()
