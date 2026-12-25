# needs: psycopg, psycopg-pool
from collections.abc import AsyncIterator

from psycopg import AsyncConnection, sql
from psycopg_pool import AsyncConnectionPool

Pool = AsyncConnectionPool[AsyncConnection]
AVERAGE = "SELECT avg(grade) FROM grades WHERE pupil = %s"


class Grades:
    def __init__(self, pool: Pool) -> None:
        self.pool = pool

    async def average(self, pupil: int) -> float:
        async with self.pool.connection() as connection:  #?
            row = await (await connection.execute(AVERAGE, (pupil,))).fetchone()  #~
        return float(row[0]) if row else 0.0

    async def export(self, table: str) -> AsyncIterator[bytes]:
        query = sql.SQL("COPY {} TO STDOUT").format(sql.Identifier(table))
        async with self.pool.connection() as connection, connection.cursor() as cursor:  #?
            async with cursor.copy(query) as copy:  #~
                async for block in copy:  #?
                    yield bytes(block)
