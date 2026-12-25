from collections.abc import Callable, Iterator
from typing import Self


class Matrix:
    def __init__(self, rows: list[list[float]]) -> None:
        self.rows = rows

    @classmethod
    def identity(cls, size: int) -> Self:
        return cls([[float(row == column) for column in range(size)] for row in range(size)])

    def __iter__(self) -> Iterator[list[float]]:
        return iter(self.rows)

    def map(self, change: Callable[[float], float]) -> "Matrix":
        return Matrix([[change(cell) for cell in row] for row in self.rows])

    def scaled(self, factor: float) -> "Matrix":
        return self.map(lambda cell: cell * factor)

    @staticmethod
    def zeros(rows: int, columns: int) -> "Matrix":
        return Matrix([[0.0] * columns for _ in range(rows)])

    @property
    def shape(self) -> tuple[int, int]:
        return len(self.rows), len(self.rows[0]) if self.rows else 0
