import re
import unicodedata


def slug(title: str, limit: int = 60) -> str:
    plain = unicodedata.normalize("NFKD", title).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "-", plain.lower()).strip("-")[:limit]


def unique(title: str, taken: set[str], limit=60) -> str:  #~
    base = candidate = slug(title, limit)
    number = 2
    while candidate in taken:
        candidate = f"{base}-{number}"
        number += 1
    return candidate


def words(title: str, separator: str = "-"):  #~
    return slug(title).split(separator)
