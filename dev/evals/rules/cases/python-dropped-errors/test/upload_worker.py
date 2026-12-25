# needs: tenacity, structlog
from concurrent.futures import Future

import structlog
from tenacity import RetryError, retry, stop_after_attempt

log = structlog.get_logger()


@retry(stop=stop_after_attempt(3))
def upload(parts: list[bytes]) -> int:
    return sum(len(part) for part in parts)


def upload_safely(parts: list[bytes]) -> int:
    try:
        return upload(parts)
    except RetryError as error:
        log.error("upload_failed", cause=str(error.last_attempt.exception()))
        return 0


def collect(futures: "list[Future[int]]") -> int:
    total = 0
    for future in futures:
        if future.exception() is None:  #~
            total += future.result()
    return total


def size_or_zero(future: "Future[int]") -> int:
    try:
        return future.result(timeout=5)
    except TimeoutError: return 0  #~
