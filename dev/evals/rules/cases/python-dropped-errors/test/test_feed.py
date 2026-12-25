import pytest


def parse(line: str) -> tuple[str, int]:
    name, count = line.split("=")
    return name, int(count)


@pytest.mark.parametrize("line", ["", "a", "a=b", "a=1=2"])
def test_bad_lines(line: str) -> None:
    with pytest.raises(ValueError):
        parse(line)


def test_never_crashes_differently() -> None:
    for number in range(256):
        try:
            parse(chr(number) * 3)
        except ValueError:
            continue
