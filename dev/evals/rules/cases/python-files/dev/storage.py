# in home
import os
import tempfile
from pathlib import Path


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def replace(path: Path, text: str) -> None:
    handle, temporary = tempfile.mkstemp(dir=path.parent)
    with os.fdopen(handle, "w", encoding="utf-8") as target:
        target.write(text)
    os.replace(temporary, path)


def remove(path: Path) -> None:
    path.unlink(missing_ok=True)
