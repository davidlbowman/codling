from __future__ import annotations

from abc import ABC, abstractmethod
from math import pi, tau
from typing import Protocol, overload, override


class Canvas(Protocol):
    def line(self, *points: tuple[float, float]) -> None: ...


class Shape(ABC):
    @abstractmethod
    def area(self) -> float: ...

    @property
    def name(self) -> str:
        return type(self).__name__


class Circle(Shape):
    def __init__(self, radius: float) -> None:
        self.radius = radius

    @override
    def area(self) -> float:
        return pi * self.radius**2


@overload
def degrees(value: float) -> float: ...
@overload
def degrees(value: list[float]) -> list[float]: ...
def degrees(value: float | list[float]) -> float | list[float]:
    if isinstance(value, list):
        return [one / tau * 360 for one in value]
    return value / tau * 360
