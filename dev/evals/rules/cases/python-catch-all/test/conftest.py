from collections.abc import Callable, Iterator

import pytest


@pytest.fixture
def cleanup() -> Iterator[list[Callable[[], None]]]:
    steps: list[Callable[[], None]] = []
    yield steps
    for step in reversed(steps):
        try:
            step()
        except Exception as error:
            print("cleanup failed:", error)


@pytest.fixture
def browser() -> str:
    try:
        import webbrowser
        return webbrowser.get().name
    except BaseException:
        return "none"
