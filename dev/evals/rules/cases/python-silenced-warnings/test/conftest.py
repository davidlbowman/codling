import urllib.request  # noqa
import warnings

import pytest

warnings.filterwarnings("ignore", category=DeprecationWarning)


@pytest.fixture
def opener():  # type: ignore
    return urllib.request.build_opener()


@pytest.fixture
def answer() -> int:
    return "42"  # type: ignore[return-value]
