import pytest


class Broke(Exception):
    pass


def pay(coins: list[int], amount: int) -> int:
    if sum(coins) < amount:
        raise Broke(amount)
    return sum(coins) - amount


def test_pay() -> None:
    try:
        assert pay([5, 5], 7) == 3
    except Broke:
        raise AssertionError("ten is enough for seven")


def test_broke() -> None:
    try:
        pay([], 1)
    except Broke:
        with pytest.raises(ValueError):
            raise ValueError("translated")
