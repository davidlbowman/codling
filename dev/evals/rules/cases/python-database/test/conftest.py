# needs: sqlalchemy, pytest
from collections.abc import Iterator

import pytest
from sqlalchemy import create_engine, text
from sqlalchemy.orm import Session


@pytest.fixture
def session() -> Iterator[Session]:
    engine = create_engine("sqlite://")
    with engine.begin() as connection:
        connection.execute(text("CREATE TABLE plants (name TEXT)"))
    with Session(engine) as current:
        yield current
        current.rollback()
    engine.dispose()
