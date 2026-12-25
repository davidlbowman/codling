import logging
from collections.abc import Iterator
from contextlib import contextmanager
from typing import Protocol

log = logging.getLogger(__name__)


class Connection(Protocol):
    def commit(self) -> None: ...

    def rollback(self) -> None: ...


@contextmanager
def transaction(connection: Connection) -> Iterator[Connection]:
    try:
        yield connection
    except BaseException:
        connection.rollback()
        raise
    connection.commit()


def commit(connection: Connection) -> None:
    try:
        connection.commit()
    except Exception as error:
        log.error("could not commit: %s", error)
        raise RuntimeError("the changes are lost") from error
