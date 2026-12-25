import pytest


def pytest_addoption(parser):
    parser.addoption("--slow", action="store_true")


@pytest.fixture
def slow(request):
    return request.config.getoption("--slow")


class Recorder:
    def __init__(self):
        self.calls = []

    def __call__(self, *args, **kwargs):
        self.calls.append((args, kwargs))


@pytest.fixture
def recorder():
    return Recorder()
