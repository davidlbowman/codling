from decimal import Decimal


class Cart:
    def __init__(self, currency: str) -> None:
        self.currency = currency
        self.lines: list[tuple[str, int, Decimal]] = []

    def add(self, sku, quantity, price):  #~
        self.lines.append((sku, quantity, price))

    def total(self):  #~
        return sum(quantity * price for _, quantity, price in self.lines)

    def is_empty(self) -> bool:
        return not self.lines

    def remove(self, sku) -> None:  #~
        self.lines = [line for line in self.lines if line[0] != sku]
