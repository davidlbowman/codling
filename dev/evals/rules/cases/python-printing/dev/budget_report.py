import sys
from typing import TextIO


class Report:
    def __init__(self, out: TextIO = sys.stdout) -> None:  #?
        self.out = out

    def line(self, name: str, cents: int) -> None:
        self.out.write(f"{name:<20}{cents / 100:>10.2f}\n")  #?

    def total(self, amounts: dict[str, int]) -> int:
        [print(name) for name in sorted(amounts)]  #~
        return sum(amounts.values())


def chart(amounts: dict[str, int]) -> int:
    largest = max(amounts.values())
    if largest > 0: print("#" * (largest // 100))  #~
    return largest
