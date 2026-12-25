import random
from functools import partial
from uuid import UUID, SafeUUID

d6 = partial(random.randrange, 1, 7)  #?
_rng = random  #?


class World:
    def __init__(self, width: int, height: int) -> None:
        self.cells = [[self._cell() for _ in range(width)] for _ in range(height)]

    def _cell(self) -> str:
        return "tree" if d6() == 6 else "grass"  #~

    def spawn(self) -> tuple[int, int]:
        row = _rng.randrange(len(self.cells))  #~
        return row, int(_rng.triangular(0, len(self.cells[0]) - 1))  #~

    def key(self) -> UUID:
        return UUID(int=random.getrandbits(128), is_safe=SafeUUID.unknown)  #~

    def count(self, kind: str) -> int:
        return sum(row.count(kind) for row in self.cells)
