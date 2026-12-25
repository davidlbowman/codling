# in home
# needs: sqlalchemy
from collections.abc import Iterator
from contextlib import contextmanager

from sqlalchemy import create_engine, text
from sqlalchemy.orm import Session, sessionmaker

engine = create_engine("postgresql+psycopg://localhost/app", pool_pre_ping=True)
make_session = sessionmaker(engine)


@contextmanager
def session() -> Iterator[Session]:
    with make_session.begin() as current:
        yield current


def healthy() -> bool:
    with engine.connect() as connection:
        return connection.execute(text("SELECT 1")).scalar_one() == 1
