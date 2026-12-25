import tomllib
from pathlib import Path


def parse(text: str) -> dict[str, object]:
    return tomllib.loads(text)


def test_round_trip(tmp_path: Path) -> None:
    path = tmp_path / "config.toml"
    path.write_text("size = 3\n")
    with open(path) as source:
        assert parse(source.read()) == {"size": 3}


def test_example() -> None:
    folder = Path(__file__).parent
    examples = [path.read_text() for path in folder.glob("*.toml")]
    assert all(parse(text) for text in examples)
