import asyncio
import logging

log = logging.getLogger(__name__)


class FeedError(Exception):
    def __init__(self, text: str, cause: BaseException | None = None) -> None:
        super().__init__(text)
        self.cause = cause


async def next_item(queue: "asyncio.Queue[str]") -> str:
    try:
        return await asyncio.wait_for(queue.get(), timeout=5)
    except asyncio.TimeoutError as error:
        log.warning("the feed is slow")
        raise FeedError("no item came", cause=error)  #?
    except asyncio.CancelledError:
        raise


async def number(queue: "asyncio.Queue[str]") -> int:
    text = await next_item(queue)
    try:
        return int(text)
    except ValueError as error:
        raise FeedError(f"bad item: {error}")  #?
