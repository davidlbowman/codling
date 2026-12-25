# in home
import random
import secrets
import uuid

_source = random.SystemRandom()


def number(low: int, high: int) -> int:
    return _source.randint(low, high)


def token() -> str:
    return secrets.token_hex(16)


def identifier() -> str:
    return str(uuid.uuid4())


def seeded(seed: int) -> random.Random:
    return random.Random(seed)
