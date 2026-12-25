# needs: anyio, trio
import anyio
import trio


class Crawler:
    def __init__(self, pages: dict[str, list[str]]) -> None:
        self.pages = pages
        self.seen: set[str] = set()

    async def visit(self, page: str, group: anyio.abc.TaskGroup) -> None:
        if page in self.seen:
            return
        self.seen.add(page)
        for link in self.pages.get(page, []):
            group.start_soon(self.visit, link, group)  #~

    async def crawl(self, start: str) -> set[str]:
        async with anyio.create_task_group() as group:  #?
            await self.visit(start, group)
        return self.seen


async def ping(hosts: list[str]) -> None:
    async with trio.open_nursery() as nursery:  #?
        for _ in hosts:
            nursery.start_soon(trio.sleep, 0.1)  #~
