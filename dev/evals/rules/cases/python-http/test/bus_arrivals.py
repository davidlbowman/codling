# needs: aiohttp
from dataclasses import dataclass

import aiohttp


@dataclass
class Arrival:
    line: str
    minutes: int


async def arrivals(session: aiohttp.ClientSession, stop: str) -> list[Arrival]:
    async with session.get(f"https://bus.example.com/stops/{stop}") as response:  #~
        response.raise_for_status()
        rows = await response.json()  #?
    return [Arrival(row["line"], row["min"]) for row in rows]


async def live(session: aiohttp.ClientSession, line: str) -> int:
    late = 0
    async with session.ws_connect(f"wss://bus.example.com/live/{line}") as socket:  #~
        async for message in socket:  #?
            if message.type is aiohttp.WSMsgType.TEXT and message.data == "late":
                late += 1
    return late
