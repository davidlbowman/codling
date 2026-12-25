import asyncio
import multiprocessing as mp
import webbrowser
from collections.abc import Callable


def square(number: int) -> int:
    return number * number


def in_parallel(work: Callable[[int], int], numbers: list[int]) -> list[int]:
    with mp.Pool(4) as pool:  #?
        return pool.map(work, numbers)


class Viewer(asyncio.SubprocessProtocol):
    def __init__(self) -> None:
        self.output = b""

    def pipe_data_received(self, fd: int, data: bytes) -> None:
        self.output += data


async def view(path: str) -> Viewer:
    loop = asyncio.get_running_loop()
    _, viewer = await loop.subprocess_exec(Viewer, "less", path)  #~
    return viewer


def show(path: str) -> bool:
    return webbrowser.open(f"file://{path}")  #?
