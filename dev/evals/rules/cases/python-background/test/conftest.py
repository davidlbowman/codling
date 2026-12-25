import asyncio
import threading
from collections.abc import AsyncIterator, Iterator
from http.server import HTTPServer, SimpleHTTPRequestHandler

import pytest


@pytest.fixture
def server() -> Iterator[str]:
    httpd = HTTPServer(("localhost", 0), SimpleHTTPRequestHandler)
    thread = threading.Thread(target=httpd.serve_forever)
    thread.start()
    yield f"http://localhost:{httpd.server_port}"
    httpd.shutdown()
    thread.join()


async def ticking() -> AsyncIterator[asyncio.Task[None]]:
    task = asyncio.get_running_loop().create_task(asyncio.sleep(10))
    yield task
    task.cancel()
