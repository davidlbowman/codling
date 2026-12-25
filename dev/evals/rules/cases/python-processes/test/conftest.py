import shutil
import subprocess
from collections.abc import Iterator

import pytest


@pytest.fixture(scope="session")
def redis_port() -> Iterator[int]:
    if shutil.which("redis-server") is None:
        pytest.skip("redis is not installed")
    server = subprocess.Popen(["redis-server", "--port", "6399"])
    yield 6399
    server.terminate()
    server.wait(timeout=5)
