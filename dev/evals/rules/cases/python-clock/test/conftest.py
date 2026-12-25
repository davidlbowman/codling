import asyncio
import datetime
import time
from collections.abc import Iterator

import pytest


@pytest.fixture
def started() -> float:
    return time.time()


@pytest.fixture(autouse=True)
def not_too_slow() -> Iterator[None]:
    before = time.monotonic()
    yield
    assert time.monotonic() - before < 5


@pytest.fixture
def today() -> datetime.date:
    asyncio.run(asyncio.sleep(0.01))
    return datetime.date.today()
