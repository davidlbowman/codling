import json
import shutil
from collections.abc import Iterator
from pathlib import Path

import pytest

DATA = Path(__file__).parent / "data"


@pytest.fixture
def order() -> dict[str, object]:
    return json.loads((DATA / "order.json").read_text())


@pytest.fixture
def workspace(tmp_path: Path) -> Iterator[Path]:
    shutil.copytree(DATA, tmp_path / "data")
    yield tmp_path
    with open(tmp_path / "log.txt", "w") as log:
        log.write("done")
