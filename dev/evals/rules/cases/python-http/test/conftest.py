# needs: aiohttp, pytest-asyncio
from collections.abc import AsyncIterator
from urllib.request import urlopen

import aiohttp
import pytest
import pytest_asyncio


@pytest_asyncio.fixture
async def api() -> AsyncIterator[aiohttp.ClientSession]:
    async with aiohttp.ClientSession(base_url="http://localhost:9000") as session:
        await session.post("/reset")
        yield session


@pytest.fixture(scope="session", autouse=True)
def server_is_up() -> None:
    with urlopen("http://localhost:9000/health", timeout=1) as reply:
        assert reply.status == 200
