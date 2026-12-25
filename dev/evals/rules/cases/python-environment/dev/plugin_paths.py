import os.path
import posixpath
from pathlib import PurePosixPath


def candidates(patterns: list[str]) -> list[str]:
    """Turns `$APP_HOME/plugins` and `~/plugins` into real folders."""
    found = []
    for pattern in patterns:
        path = os.path.expandvars(pattern)  #~
        path = os.path.normpath(path)
        if path not in found:
            found.append(path)
    return found


def module_name(path: str) -> str:
    stem = PurePosixPath(path).stem
    return stem.replace("-", "_")


def join(base: str, *parts: str) -> str:
    return posixpath.join(base, *parts)
