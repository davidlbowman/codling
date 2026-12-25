import hashlib
import hmac
from uuid import NAMESPACE_URL, UUID, uuid5

SHOP = uuid5(NAMESPACE_URL, "https://shop.example.com")


def product_id(sku: str) -> UUID:
    return uuid5(SHOP, sku.strip().upper())


def bucket(user: str, experiment: str, buckets: int) -> int:
    """Looks random, but the same user always gets the same bucket."""
    digest = hashlib.sha256(f"{experiment}:{user}".encode()).digest()
    return int.from_bytes(digest[:8], "big") % buckets


def sign(key: bytes, sku: str) -> str:
    return hmac.new(key, sku.encode(), "sha256").hexdigest()


def parse(text: str) -> UUID:
    return UUID(text)
