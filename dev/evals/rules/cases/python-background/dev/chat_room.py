import asyncio
from collections.abc import Awaitable, Callable

Send = Callable[[str], Awaitable[None]]


class Room:
    def __init__(self) -> None:
        self.members: dict[str, Send] = {}

    def join(self, name: str, send: Send) -> None:
        self.members[name] = send
        asyncio.create_task(self.announce(f"{name} is here"))  #~

    async def announce(self, text: str) -> None:
        for send in self.members.values():
            await send(text)

    async def say(self, name: str, text: str) -> None:
        others = [send for member, send in self.members.items() if member != name]
        await asyncio.gather(*(send(f"{name}: {text}") for send in others))  #?
