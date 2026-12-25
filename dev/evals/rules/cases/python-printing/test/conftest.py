import sys

import pytest


@pytest.fixture(autouse=True)
def announce(request: pytest.FixtureRequest) -> None:
    print(f"--- {request.node.name}")
    sys.stderr.write("starting\n")


def pytest_sessionfinish(session: pytest.Session, exitstatus: int) -> None:
    print("tests failed:", session.testsfailed, "exit:", exitstatus)


@pytest.fixture
def shown(capfd: pytest.CaptureFixture[str]) -> str:
    print("before")
    return capfd.readouterr().out
