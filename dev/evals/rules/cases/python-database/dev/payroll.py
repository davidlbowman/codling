# needs: psycopg
from decimal import Decimal

import psycopg
from psycopg.rows import dict_row


def salaries(url: str, month: str) -> dict[str, Decimal]:
    with psycopg.connect(url, row_factory=dict_row) as connection:  #~
        rows = connection.execute(  #~
            "SELECT person, amount FROM salaries WHERE month = %s", [month]
        ).fetchall()
    return {row["person"]: row["amount"] for row in rows}


def raise_all(cursor: psycopg.Cursor, percent: int) -> int:
    cursor.execute("UPDATE salaries SET amount = amount * %s", [1 + percent / 100])  #~
    return cursor.rowcount


def yearly(monthly: dict[str, Decimal]) -> dict[str, Decimal]:
    return {person: amount * 13 for person, amount in monthly.items()}
