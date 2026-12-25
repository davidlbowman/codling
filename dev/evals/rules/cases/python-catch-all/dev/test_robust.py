import pytest


def halve(number: int) -> int:
    if number % 2:
        raise ValueError(number)
    return number // 2


def test_never_raises_for_even() -> None:
    for number in range(0, 100, 2):
        try:
            halve(number)
        except Exception as error:
            pytest.fail(f"{number}: {error}")


def test_cleanup() -> None:
    try:
        halve(3)
    except:
        pass
