import pytest


def tariff(zone: int, reduced: bool) -> int:
    base = 280 if zone == 1 else 340
    return base // 2 if reduced else base


@pytest.fixture
def zones():
    return [1, 2, 3]


def test_reduced_is_half(zones):
    for zone in zones:
        assert tariff(zone, True) * 2 == tariff(zone, False)


def helper(value):
    return value


def test_center():
    assert helper(tariff(1, False)) == 280
