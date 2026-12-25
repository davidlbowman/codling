# in home
# needs: numpy
import os

import numpy as np

_generator = np.random.default_rng()


def salt() -> bytes:
    return os.urandom(16)


def normal(count: int, spread: float) -> np.ndarray:
    return _generator.normal(0, spread, count)


def pick(values: list[str]) -> str:
    return str(_generator.choice(values))
