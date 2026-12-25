import base64
import hashlib
import string
from collections.abc import Callable
from dataclasses import dataclass


@dataclass(frozen=True)
class Rules:
    length: int = 12
    digits: bool = True


def strong(password: str, rules: Rules) -> bool:
    if len(password) < rules.length:
        return False
    return not rules.digits or any(letter in string.digits for letter in password)


def hashed(password: str, salt: bytes) -> str:
    digest = hashlib.scrypt(password.encode(), salt=salt, n=2**14, r=8, p=1)
    return base64.b64encode(salt + digest).decode()


def suggest(randbelow: Callable[[int], int], rules: Rules) -> str:
    letters = string.ascii_letters + string.digits
    return "".join(letters[randbelow(len(letters))] for _ in range(rules.length))


def tokens(text: str) -> list[str]:
    return text.casefold().split()
