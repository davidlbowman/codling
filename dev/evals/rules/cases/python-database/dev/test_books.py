import sqlite3

import pytest

SCHEMA = "CREATE TABLE books (title TEXT PRIMARY KEY)"


@pytest.fixture
def connection() -> sqlite3.Connection:
    result = sqlite3.connect(":memory:")
    result.execute(SCHEMA)
    return result


def test_no_duplicates(connection: sqlite3.Connection) -> None:
    connection.execute("INSERT INTO books VALUES ('Emma')")
    with pytest.raises(sqlite3.IntegrityError):
        connection.execute("INSERT INTO books VALUES ('Emma')")
    connection.commit()
    assert connection.execute("SELECT count(*) FROM books").fetchone() == (1,)
