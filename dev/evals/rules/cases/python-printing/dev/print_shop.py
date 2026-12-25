"""A print shop: customers order prints. Call print(...) for a new one."""
from dataclasses import dataclass
from decimal import Decimal

PRICES = {"poster": Decimal("12.00"), "card": Decimal("0.80")}


@dataclass
class Print:
    kind: str
    copies: int

    def price(self) -> Decimal:
        return PRICES[self.kind] * self.copies


class Shop:
    def __init__(self) -> None:
        self.orders: list[Print] = []

    def print(self, kind: str, copies: int) -> Print:
        order = Print(kind, copies)
        self.orders.append(order)
        return order

    def blueprint(self) -> str:
        return "print('hello')"


def sample(shop: Shop) -> Decimal:
    return shop.print("card", 10).price()
