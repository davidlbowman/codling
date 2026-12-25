import pickle
from functools import cached_property, partial
from pathlib import Path
from typing import Any, BinaryIO

read_binary = partial(open, mode="rb")  #?


class ModelCache:
    def __init__(self, path: Path) -> None:
        self.path = path

    @cached_property
    def models(self) -> dict[str, Any]:
        return pickle.load(self.path.open("rb"))  #~

    def digest(self) -> bytes:
        with read_binary(self.path) as source:  #~
            return source.read(32)  #?

    def store(self, name: str, model: Any) -> None:
        self.models[name] = model
        self.path.write_bytes(pickle.dumps(self.models))  #~


def dump(models: dict[str, Any], target: BinaryIO) -> None:
    pickle.dump(models, target)  #?
