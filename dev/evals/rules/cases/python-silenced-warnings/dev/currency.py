from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from decimal import Decimal

# fmt: off
RATES = {
    "EUR": 1.00, "USD": 1.09,
    "GBP": 0.85, "JPY": 163.2,
}
# fmt: on


def convert(amount: "Decimal", currency: str) -> float:
    return float(amount) * RATES[currency]


def symbol(currency: str) -> str:
    symbols: dict[str, str] = {"EUR": "€", "USD": "$"}
    return symbols.get(currency)  # type: ignore[return-value]  # TODO  #~


def parse(text: str) -> float:
    return float(text[1:])  # type: ignore # does not work otherwise  #~


def debug() -> None:  # pragma: no cover
    raise SystemExit(str(RATES))
