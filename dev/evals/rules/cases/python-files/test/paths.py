import mimetypes
import os.path
from pathlib import Path, PurePath
from zipfile import ZipFile
from io import BytesIO


def safe(root: PurePath, wanted: str) -> PurePath:
    joined = PurePath(os.path.normpath(root / wanted))
    if not joined.is_relative_to(root):
        raise PermissionError(f"{wanted} is outside of {root}")
    return joined


def content_type(name: str) -> str:
    return mimetypes.guess_type(name)[0] or "application/octet-stream"


def in_archive(content: bytes) -> dict[str, bytes]:
    with ZipFile(BytesIO(content)) as archive:
        return {name: archive.read(name) for name in archive.namelist()}


def numbered(path: Path, number: int) -> Path:
    return path.with_stem(f"{path.stem}-{number}")
