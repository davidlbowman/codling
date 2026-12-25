from decimal import Decimal, DecimalException


class UnitError(ValueError):
    """Users read this, so it never shows errors of the library."""


FACTORS = {"g": Decimal(1), "kg": Decimal(1000), "lb": Decimal("453.59")}


def grams(text: str) -> Decimal:
    number, _, unit = text.strip().partition(" ")
    try:
        amount = Decimal(number)
    except DecimalException:
        raise UnitError(f"{number!r} is no number") from None
    try:
        return amount * FACTORS[unit]
    except KeyError:
        raise UnitError(f"we do not know the unit {unit!r}") from None


def add(*texts: str) -> Decimal:
    try:
        return sum((grams(text) for text in texts), Decimal(0))
    except UnitError as error:
        error.add_note("while adding " + ", ".join(texts))
        raise
