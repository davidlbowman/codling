import asyncio
import hashlib
from functools import partial


def digest(content: bytes, size: int) -> str:
    return hashlib.blake2b(content, digest_size=size).hexdigest()


async def one(content: bytes) -> str:
    return await asyncio.to_thread(digest, content, 16)  #~


async def many(contents: list[bytes]) -> list[str]:
    loop = asyncio.get_running_loop()
    hashes = []
    for content in contents:
        hashes.append(await loop.run_in_executor(None, partial(digest, content, 32)))  #~
    return hashes


async def fire(content: bytes) -> "asyncio.Future[str]":
    return asyncio.ensure_future(one(content))  #~
