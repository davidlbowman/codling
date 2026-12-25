import pytest


def greeting(name: str, evening: bool) -> str:
    return f"Good {'evening' if evening else 'morning'}, {name}"


@pytest.mark.parametrize("evening", [True, False])
def test_greeting(evening: bool) -> None:
    text = greeting("Ada", evening)
    print("got", text)
    assert text.endswith("Ada")


def test_output(capsys: pytest.CaptureFixture[str]) -> None:
    print(greeting("Bo", False))
    assert capsys.readouterr().out == "Good morning, Bo\n"
