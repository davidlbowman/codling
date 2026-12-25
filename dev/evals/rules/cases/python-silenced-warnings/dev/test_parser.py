import warnings

import pytest


def parse(value: str) -> int:
    return int(value)


@pytest.mark.filterwarnings("ignore")
def test_wrong_type() -> None:
    with pytest.raises(TypeError):
        parse(None)  # type: ignore


def test_quiet() -> None:
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        assert parse("4") == 4


def test_unused() -> None:
    unused = parse("1")  # noqa
