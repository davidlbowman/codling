# needs: sqlalchemy, pandas, duckdb
import duckdb as duck
import pandas as pd
from sqlalchemy import Engine, create_engine as build, text
from sqlalchemy.ext.asyncio import AsyncSession as Db

engine: Engine = build("sqlite:///meters.db")  #?


def readings(house: int) -> pd.DataFrame:
    return pd.read_sql(text("SELECT * FROM readings WHERE house = :h"), engine, params={"h": house})  #~


def record(house: int, liters: int) -> None:
    with engine.begin() as connection:  #?
        connection.execute(  #~
            text("INSERT INTO readings VALUES (:house, :liters)"),
            {"house": house, "liters": liters},
        )


async def close_month(db: Db, month: str) -> None:
    async with db.begin():  #?
        await db.execute(text("UPDATE readings SET closed = :m"), {"m": month})  #~


def largest(path: str) -> int:
    row = duck.sql(f"SELECT max(liters) FROM '{path}'").fetchone()  #~
    return row[0] if row else 0
