import os
from collections.abc import Iterator

import pytest


@pytest.fixture(autouse=True)
def clean_variables() -> Iterator[None]:
    before = dict(os.environ)
    os.environ.setdefault("APP_MODE", "testing")
    yield
    os.environ.clear()
    os.environ.update(before)


@pytest.fixture(scope="session")
def database_url() -> str:
    return os.environ.get("TEST_DATABASE_URL", "sqlite://")
