import csv
import io
import json
from collections.abc import Iterable
from pathlib import Path


def to_csv(rows: Iterable[dict[str, str]], columns: list[str]) -> str:
    buffer = io.StringIO()
    writer = csv.DictWriter(buffer, fieldnames=columns)
    writer.writeheader()
    writer.writerows(rows)
    return buffer.getvalue()


def to_json(rows: Iterable[dict[str, str]]) -> bytes:
    return json.dumps(list(rows)).encode()


def target(folder: Path, name: str, kind: str) -> Path:
    return (folder / name).with_suffix(f".{kind}")


def first_line(content: bytes) -> str:
    with io.BytesIO(content) as stream:
        return stream.readline().decode().rstrip()
