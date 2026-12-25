import sqlite3
from collections.abc import Iterable


def where(filters: dict[str, object]) -> tuple[str, list[object]]:
    if not filters:
        return "", []
    text = " AND ".join(f"{column} = ?" for column in filters)
    return f" WHERE {text}", list(filters.values())


def select(table: str, columns: Iterable[str], **filters: object) -> tuple[str, list[object]]:
    condition, values = where(filters)
    return f"SELECT {', '.join(columns)} FROM {table}{condition}", values


def explain(error: sqlite3.IntegrityError) -> str:
    if error.sqlite_errorname == "SQLITE_CONSTRAINT_UNIQUE":
        return "this exists already"
    return "this does not fit to the rest"


def from_row(row: sqlite3.Row) -> dict[str, object]:
    return {key: row[key] for key in row.keys()}


def complete(statement: str) -> bool:
    return sqlite3.complete_statement(statement)
