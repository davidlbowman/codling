from decimal import Decimal
from typing import Any


class Order:
    def __init__(self, lines: list[dict[str, Any]]) -> None:
        self.lines = lines

    def total(self) -> Decimal:
        return sum(line["price"] for line in self.lines)  # type: ignore  #~

    def first(self) -> str:
        return self.lines[0]["name"]  # type: ignore[no-any-return]  #~

    def reference(self) -> str:
        value = self.lines[0].get("ref")
        return value.upper()  # type: ignore[union-attr]  # the import refuses lines without a ref
