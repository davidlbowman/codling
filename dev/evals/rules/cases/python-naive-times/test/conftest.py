import datetime as dt

import pytest


@pytest.fixture
def now() -> dt.datetime:
    return dt.datetime(2024, 5, 1, 12, 0)


@pytest.fixture
def yesterday(now: dt.datetime) -> dt.datetime:
    return now - dt.timedelta(days=1)


def pytest_report_header() -> str:
    return f"started at {dt.datetime.now():%H:%M}, utc {dt.datetime.utcnow():%H:%M}"
