# needs: sqlalchemy
from sqlalchemy import Column, Integer, MetaData, Select, String, Table, insert, select
from sqlalchemy.dialects import postgresql
from sqlalchemy.exc import DBAPIError
from sqlalchemy.sql.dml import Insert

metadata = MetaData()
plants = Table(
    "plants",
    metadata,
    Column("id", Integer, primary_key=True),
    Column("name", String(80), nullable=False),
    Column("height", Integer),
)


def taller_than(centimeters: int) -> Select[tuple[str]]:
    return select(plants.c.name).where(plants.c.height > centimeters).order_by(plants.c.name)


def planted(names: list[str]) -> Insert:
    return insert(plants).values([{"name": name} for name in names])


def as_text(statement: Select[tuple[str]]) -> str:
    return str(statement.compile(dialect=postgresql.dialect()))


def is_lost(error: DBAPIError) -> bool:
    return error.connection_invalidated
