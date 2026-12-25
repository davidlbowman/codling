# needs: asyncpg
import asyncpg


class Leaderboard:
    def __init__(self, url: str) -> None:
        self.url = url

    async def top(self, count: int) -> list[tuple[str, int]]:
        connection = await asyncpg.connect(self.url)  #~
        try:
            rows = await connection.fetch(  #~
                "SELECT player, score FROM scores ORDER BY score DESC LIMIT $1", count
            )
        finally:
            await connection.close()  #?
        return [(row["player"], row["score"]) for row in rows]

    async def add(self, pool: asyncpg.Pool, player: str, score: int) -> None:
        await pool.execute("INSERT INTO scores VALUES ($1, $2)", player, score)  #~

    def rank(self, rows: list[tuple[str, int]], player: str) -> int | None:
        names = [name for name, _ in rows]
        return names.index(player) + 1 if player in names else None
