# needs: httpx
import hashlib
import hmac
from collections.abc import Callable

import httpx

Sender = Callable[..., httpx.Response]


def signature(secret: bytes, body: bytes) -> str:
    return hmac.new(secret, body, hashlib.sha256).hexdigest()


def deliver(url: str, body: bytes, secret: bytes, send: Sender = httpx.post) -> bool:  #?
    reply = send(url, content=body, headers={"X-Signature": signature(secret, body)})  #?
    return reply.is_success


def broadcast(urls: list[str], body: bytes, secret: bytes) -> list[str]:
    failed = []
    with httpx.Client(timeout=5) as client:  #?
        for url in urls:
            headers = {"X-Signature": signature(secret, body)}
            if client.post(url, content=body, headers=headers).is_error:  #~
                failed.append(url)
    return failed
